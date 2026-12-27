//! Cases written for this project, for behaviour that the test suite of CSL
//! does not cover. `conformance/corpus/README.md` describes the files.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::compare::{self, Verdict};
use crate::engine::{Paths, Spec, ask_all};
use crate::{read_json, workers};

/// The version whose answers the files contain.
const CITEPROC_JS: &str = "2.5.0";

type Result<T> = std::result::Result<T, String>;

/// A text that belongs to one citation or to the whole bibliography.
#[derive(Debug)]
struct Check {
    expected: String,
    /// The answer of citeproc-js, if it is another one.
    citeproc_js: Option<String>,
}

#[derive(Debug)]
pub struct Case {
    /// Like the names in the test suite: the group, `_` and what is tested.
    pub name: String,
    pub why: String,
    /// The language that the user has chosen for the document.
    lang: Option<String>,
    pub style: String,
    is_note: bool,
    pub items: Value,
    /// The cites of each citation.
    citations: Vec<Value>,
    /// The number of the note for each citation.
    notes: Vec<u32>,
    checks: Vec<Check>,
    bibliography: Option<Check>,
}

fn known_keys(value: &Value, keys: &[&str]) -> Result<()> {
    let object = value.as_object().ok_or("not an object")?;
    match object.keys().find(|key| !keys.contains(&key.as_str())) {
        Some(key) => Err(format!("unknown key {key}")),
        None => Ok(()),
    }
}

/// Takes what is expected out of the object that describes the input.
fn check(input: &mut Value) -> Result<Option<Check>> {
    let input = input.as_object_mut().ok_or("not an object")?;
    let text = |value: Value| match value {
        Value::String(text) => Ok(text),
        Value::Array(entries) => {
            let entry = |entry: &Value| {
                let text = entry.as_str().ok_or("an entry is no text")?;
                Ok(format!("  <div class=\"csl-entry\">{text}</div>\n"))
            };
            let entries = entries.iter().map(entry).collect::<Result<String>>()?;
            Ok(format!("<div class=\"csl-bib-body\">\n{entries}</div>"))
        }
        _ => Err("the expected text is no text".to_owned()),
    };
    let citeproc_js = input.shift_remove("citeproc-js").map(text).transpose()?;
    match input.shift_remove("expected").map(text).transpose()? {
        Some(expected) if citeproc_js.as_ref() == Some(&expected) => {
            Err("citeproc-js does not differ".to_owned())
        }
        Some(expected) => Ok(Some(Check {
            expected,
            citeproc_js,
        })),
        None if citeproc_js.is_some() => Err("nothing is expected".to_owned()),
        None => Ok(None),
    }
}

/// Puts a style together from the parts that matter for a case.
fn style(name: &str, case: &Value) -> String {
    let part = |value: &Value, key: &str, start: &str, end: &str| match value[key].as_str() {
        Some(text) => format!("{start}{text}{end}"),
        None => String::new(),
    };
    let area = |element: &str, value: &Value| {
        let attributes = part(value, "attributes", " ", "");
        let sort = part(value, "sort", "\n    <sort>", "</sort>");
        let delimiter = value["delimiter"].as_str().unwrap_or("; ");
        let layout = value["layout"].as_str().unwrap_or_default();
        let delimiter = match element {
            "citation" => format!(" delimiter=\"{delimiter}\""),
            _ => String::new(),
        };
        format!(
            "  <{element}{attributes}>{sort}\n    <layout{delimiter}>{layout}</layout>\n  </{element}>\n"
        )
    };
    let class = case["class"].as_str().unwrap_or("in-text");
    let attributes = part(case, "style", " ", "");
    let version = match attributes.contains(" version=") {
        true => "",
        false => " version=\"1.0\"",
    };
    let mut out = format!(
        "<style xmlns=\"http://purl.org/net/xbiblio/csl\" class=\"{class}\"{version}{}>\n  \
         <info>\n    <title>{name}</title>\n    <id>{name}</id>\n    \
         <updated>2026-01-01T00:00:00+00:00</updated>\n  </info>\n",
        attributes
    );
    let lang = case["lang"].as_str().unwrap_or("en");
    let lang = lang.split('-').next().unwrap_or_default();
    let start = format!("  <locale xml:lang=\"{lang}\"><terms>");
    out += &part(case, "terms", &start, "</terms></locale>\n");
    out += &part(case, "macros", "  ", "\n");
    out += &area("citation", &case["citation"]);
    if !case["bibliography"].is_null() {
        out += &area("bibliography", &case["bibliography"]);
    }
    out + "</style>"
}

fn read(name: String, mut case: Value) -> Result<Case> {
    let keys = [
        "why",
        "lang",
        "class",
        "style",
        "terms",
        "macros",
        "citation",
        "bibliography",
        "references",
        "citations",
    ];
    known_keys(&case, &keys)?;
    let parts = ["attributes", "sort", "delimiter", "layout"];
    known_keys(&case["citation"], &parts)?;
    let mut bibliography = None;
    if !case["bibliography"].is_null() {
        bibliography = check(&mut case["bibliography"])?;
        known_keys(&case["bibliography"], &parts)?;
    }
    let style = style(&name, &case);
    let list = |value: Value| match value {
        Value::Array(list) => list,
        _ => Vec::new(),
    };
    let mut references = list(case["references"].take());
    let (mut citations, mut notes, mut checks) = (Vec::new(), Vec::new(), Vec::new());
    for (index, reference) in references.iter_mut().enumerate() {
        // A reference with a text of its own is cited alone.
        let found = check(reference)?;
        let object = reference.as_object_mut().ok_or("not an object")?;
        let id = object.entry("id").or_insert(json!((index + 1).to_string()));
        let id = id.clone();
        object.entry("type").or_insert(json!("book"));
        if let Some(found) = found {
            citations.push(json!([{ "id": id }]));
            notes.push(citations.len() as u32);
            checks.push(found);
        }
    }
    for mut citation in list(case["citations"].take()) {
        checks.push(check(&mut citation)?.ok_or("nothing is expected")?);
        known_keys(&citation, &["cites", "note"])?;
        citations.push(citation["cites"].take());
        let note = citation["note"].as_u64();
        notes.push(note.map_or(citations.len() as u32, |note| note as u32));
    }
    if checks.is_empty() && bibliography.is_none() {
        return Err("nothing is expected".to_owned());
    }
    Ok(Case {
        why: case["why"].as_str().ok_or("no reason")?.to_owned(),
        lang: case["lang"].as_str().map(str::to_owned),
        is_note: case["class"] == "note",
        items: references.into(),
        name,
        style,
        citations,
        notes,
        checks,
        bibliography,
    })
}

fn read_all(dir: &Path) -> Result<Vec<Case>> {
    let list = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<_> = list.flatten().map(|entry| entry.path()).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == "json"));
    files.sort();
    let mut cases = Vec::new();
    for path in files {
        let group = path.file_stem().unwrap_or_default().to_string_lossy();
        let Value::Object(file) = read_json(&path)? else {
            return Err(format!("{}: not an object", path.display()));
        };
        for (name, case) in file {
            let name = format!("{group}_{name}");
            let context = name.clone();
            cases.push(read(name, case).map_err(|e| format!("{context}: {e}"))?);
        }
    }
    Ok(cases)
}

/// The cases in the order of their names.
pub fn all(paths: &Paths) -> Result<Vec<Case>> {
    read_all(&paths.root.join("conformance/corpus"))
}

impl Case {
    pub fn job(&self) -> Value {
        let citations = self.citations.iter().enumerate().map(|(index, cites)| {
            json!({
                "citationID": format!("c{index}"),
                "citationItems": cites,
                "properties": { "noteIndex": self.notes[index] },
            })
        });
        json!({
            "work": "document",
            "lang": self.lang,
            "style": self.style,
            "items": self.items,
            "citations": citations.collect::<Vec<_>>(),
            "modules": false,
        })
    }

    /// All texts that an engine gives another answer for, with what was wanted.
    fn differences<'a>(&'a self, answer: &Value, is_reference: bool) -> Vec<(&'a str, String)> {
        let error = answer["error"].as_str();
        let citations = self.checks.iter().zip(0..);
        let citations = citations.map(|(check, i)| (check, &answer["citations"][i], false));
        let bibliography = self.bibliography.iter();
        let bibliography = bibliography.map(|check| (check, &answer["bibliography"], true));
        let compared = citations
            .chain(bibliography)
            .map(|(check, actual, is_all)| {
                let own = check.citeproc_js.as_ref().filter(|_| is_reference);
                let wanted = own.unwrap_or(&check.expected).as_str();
                let actual = error.or(actual.as_str()).unwrap_or_default();
                (wanted, actual, compare::texts(wanted, actual, is_all))
            });
        let different = compared.filter(|(.., verdict)| *verdict == Verdict::Different);
        different
            .map(|(wanted, actual, _)| (wanted, actual.to_owned()))
            .collect()
    }

    /// The case as one or two files in the format of the test suite, with their
    /// names. What stands between the sections is a comment there.
    fn fixtures(&self) -> Vec<(String, String)> {
        let section = |name: &str, text: &str| {
            format!(">>==== {name} ====>>\n{text}\n<<==== {name} ====<<\n\n")
        };
        let json = |value: &Value| format!("{value:#}");
        // The format has no language for a document but that of its style.
        let style = match &self.lang {
            Some(lang) => {
                let version = " version=\"1.0\"";
                let both = format!("{version} default-locale=\"{lang}\"");
                &self.style.replacen(version, &both, 1)
            }
            None => &self.style,
        };
        let start = |mode: &str, result: &str, others: &str| {
            let mut out = format!("{}\n\n", self.why);
            if !others.is_empty() {
                out += &format!("citeproc-js {CITEPROC_JS} gives instead:\n\n{others}\n\n");
            }
            out + &section("MODE", mode)
                + &section("RESULT", result)
                + &section("CSL", style)
                + &section("INPUT", &json(&self.items))
        };
        let mut files = Vec::new();
        if !self.checks.is_empty() {
            let last = self.checks.len() - 1;
            let lines = |text: fn(&Check) -> &str| {
                let line = |(index, check): (usize, &Check)| match self.is_note {
                    // Only the last citation is new.
                    true if index == last => format!(">>[{index}] {}", text(check)),
                    true => format!("..[{index}] {}", text(check)),
                    false => text(check).to_owned(),
                };
                let lines = self.checks.iter().enumerate().map(line);
                lines.collect::<Vec<_>>().join("\n")
            };
            let expected = lines(|check| &check.expected);
            let other = lines(|check| check.citeproc_js.as_ref().unwrap_or(&check.expected));
            let other = if other == expected { "" } else { &other };
            let mut text = start("citation", &expected, other);
            if self.is_note {
                let steps = self.job()["citations"].take();
                let steps = steps.as_array().into_iter().flatten();
                let mut before = Vec::new();
                let steps = steps.map(|step| {
                    let own = json!([step["citationID"], step["properties"]["noteIndex"]]);
                    let step = json!([step, before, []]);
                    before.push(own);
                    step
                });
                text += &section("CITATIONS", &json(&steps.collect()));
            } else {
                text += &section("CITATION-ITEMS", &json(&json!(self.citations)));
            }
            files.push((self.name.clone(), text));
        }
        if let Some(check) = &self.bibliography {
            let other = check.citeproc_js.as_deref().unwrap_or_default();
            let text = start("bibliography", &check.expected, other);
            let name = match self.checks.is_empty() {
                true => self.name.clone(),
                false => format!("{}Bibliography", self.name),
            };
            files.push((name, text));
        }
        files
    }

    pub fn len(&self) -> usize {
        self.checks.len() + usize::from(self.bibliography.is_some())
    }
}

/// Runs the cases with `filter` in their name. For citeproc-js, the texts must
/// be those that the files say it gives.
pub fn run(paths: &Paths, engine: &str, filter: &str) -> Result<()> {
    let mut cases = read_all(&paths.root.join("conformance/corpus"))?;
    cases.retain(|case| case.name.contains(filter));
    let jobs: Vec<Value> = cases.iter().map(Case::job).collect();
    let spec = Spec::find(engine, paths)?;
    let answers = ask_all(&spec, &jobs, workers(), Duration::from_secs(20));
    let is_reference = engine == "citeproc-js";
    let is_strict = is_reference || engine == "citeprocx";
    let mut different = 0;
    for (case, answer) in cases.iter().zip(&answers) {
        let found = case.differences(answer, is_reference);
        different += found.len();
        if is_strict || !filter.is_empty() {
            for (wanted, actual) in found {
                println!(
                    "--- {}: {}\nexpected: {wanted}\nactual:   {actual}",
                    case.name, case.why
                );
            }
        }
    }
    let total: usize = cases.iter().map(Case::len).sum();
    let as_expected = if is_reference { "recorded" } else { "expected" };
    println!(
        "{engine}: {} of {total} texts in {} cases are as {as_expected}",
        total - different,
        cases.len()
    );
    if is_strict && different > 0 {
        return Err(format!("{different} texts are not as {as_expected}"));
    }
    Ok(())
}

/// Writes the cases as files for the test suite, to contribute them.
pub fn export(paths: &Paths, dir: &str) -> Result<()> {
    let dir = Path::new(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let cases = read_all(&paths.root.join("conformance/corpus"))?;
    let files: Vec<_> = cases.iter().flat_map(Case::fixtures).collect();
    for (name, text) in &files {
        let path = dir.join(format!("{name}.txt"));
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("{} files in {}", files.len(), dir.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use citeprocx::{
        Authors, Citation, Cite, Document, Limits, Locale, OutputFormat, Reference, StyleFile,
    };

    use super::*;

    /// Renders a case without an adapter, and with a small locale file that was
    /// written for this project, so that no downloads are necessary.
    fn render(case: &Case, locale: &Locale) -> Result<Value> {
        let limits = Limits::default();
        let error = |e: citeprocx::Error| format!("{}: {e}", case.name);
        let style = StyleFile::parse(case.style.as_bytes(), &limits).map_err(error)?;
        let StyleFile::Independent(style) = style else {
            return Err("the style only names its parent".to_owned());
        };
        let references = case.items.to_string();
        let references = Reference::parse_all(references.as_bytes(), &limits).map_err(error)?;
        let mut document = Document::new(
            &style,
            case.lang.as_deref(),
            &[locale],
            OutputFormat::Html,
            limits,
        );
        document.add_references(references);
        for (cites, note) in case.citations.iter().zip(case.notes.iter().copied()) {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let cite = |cite: &Value| Cite {
                id: text(&cite["id"]),
                locator: text(&cite["locator"]),
                label: text(&cite["label"]),
                prefix: text(&cite["prefix"]),
                suffix: text(&cite["suffix"]),
                authors: match (&cite["suppress-author"], &cite["author-only"]) {
                    (Value::Bool(true), _) => Authors::Hidden,
                    (_, Value::Bool(true)) => Authors::Only,
                    _ => Authors::Shown,
                },
            };
            let cites = cites.as_array().into_iter().flatten().map(cite).collect();
            document
                .push_citation(Citation { cites, note })
                .map_err(error)?;
        }
        document.update().map_err(error)?;
        let citations = (0..case.citations.len()).map(|i| document.citation(i));
        let entries = document.bibliography();
        let entries = entries.map(|e| format!("<div class=\"csl-entry\">{}</div>", e.text));
        let entries = entries.collect::<String>();
        Ok(json!({
            "citations": citations.collect::<Vec<_>>(),
            "bibliography": format!("<div class=\"csl-bib-body\">{entries}</div>"),
        }))
    }

    #[test]
    fn citeprocx_gives_the_expected_texts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let locale = root.join("../bindings/cases/files/locales-en-US.xml");
        let locale = std::fs::read(locale).unwrap();
        let locale = Locale::parse(&locale, &Limits::default()).unwrap();
        for case in read_all(&root.join("corpus")).unwrap() {
            let found = case.differences(&render(&case, &locale).unwrap(), false);
            assert!(found.is_empty(), "{}: {found:#?}", case.name);
        }
    }

    #[test]
    fn writes_files_for_the_test_suite() {
        let case = json!({
            "why": "x",
            "lang": "de-DE",
            "class": "note",
            "citation": { "layout": "<text value='a'/>" },
            "bibliography": { "layout": "<text value='b'/>", "expected": ["b"], "citeproc-js": [] },
            "references": [{ "expected": "a" }, { "expected": "a", "citeproc-js": "c" }],
        });
        let files = read("a_B".to_owned(), case).unwrap().fixtures();
        let [(name, citations), (other, bibliography)] = files.as_slice() else {
            panic!("{files:?}");
        };
        assert_eq!([name.as_str(), other], ["a_B", "a_BBibliography"]);
        assert!(citations.contains("gives instead:\n\n..[0] a\n>>[1] c\n"));
        assert!(citations.contains(" version=\"1.0\" default-locale=\"de-DE\">"));
        let parsed = crate::fixture::parse(name, citations).unwrap();
        assert_eq!(parsed.expected, "..[0] a\n>>[1] a");
        assert_eq!(parsed.job["citations"][1][1], json!([["c0", 1]]));
        let parsed = crate::fixture::parse(other, bibliography).unwrap();
        assert!(parsed.bibliography && parsed.expected.contains(">b</div>"));
    }

    #[test]
    fn rejects_mistakes_in_the_files() {
        let read = |case: Value| read("a_B".to_owned(), case);
        let good = json!({ "why": "x", "citation": { "layout": "" }, "references": [{ "expected": "a" }] });
        assert_eq!(read(good.clone()).unwrap().citations.len(), 1);
        for (key, value, message) in [
            ("wy", json!("x"), "unknown key wy"),
            ("why", json!(null), "no reason"),
            ("references", json!([{}]), "nothing is expected"),
            (
                "references",
                json!([{ "expected": "a", "citeproc-js": "a" }]),
                "citeproc-js does not differ",
            ),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert_eq!(read(bad).unwrap_err(), message);
        }
    }
}
