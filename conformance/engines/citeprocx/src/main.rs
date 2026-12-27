//! Adapter for citeprocx.

use std::collections::BTreeSet;
use std::mem;
use std::path::{Path, PathBuf};
use std::time::Instant;

use citeprocx::{
    Abbreviations, Authors, Cite, Document, Limits, Locale, Multilingual, OutputFormat, Reference,
    Style, StyleFile, Version, Versions,
};
use conformance_adapter::{
    Citation, Engine, Job, Output, Value, Work, final_document, serve, text,
};

/// What citeproc-js writes if a style renders nothing for a reference. The
/// test suite expects it, while citeprocx leaves the choice to the caller.
const NOTHING: &str = "[CSL STYLE ERROR: reference with no printed form.]";

struct Citeprocx {
    /// The directory with the modules for jurisdictions.
    modules: Option<PathBuf>,
}

fn citation(citation: &Citation) -> citeprocx::Citation {
    let cite = |value: &Value| {
        let get = |key: &str| text(&value[key]).unwrap_or_default();
        Cite {
            id: get("id"),
            locator: get("locator"),
            label: get("label"),
            prefix: get("prefix"),
            suffix: get("suffix"),
            authors: if value["author-only"] == true {
                Authors::Only
            } else if value["suppress-author"] == true {
                Authors::Hidden
            } else {
                Authors::Shown
            },
        }
    };
    citeprocx::Citation {
        cites: citation.items.iter().map(cite).collect(),
        note: citation.note,
    }
}

/// Renders a citation whose cites state their positions, as citeproc-js allows.
/// Earlier citations of the same references give them these positions.
fn repeated(document: &mut Document, items: &[Value]) -> Result<String, citeprocx::Error> {
    const IBID: u64 = 2;
    const IBID_WITH_LOCATOR: u64 = 3;
    let citation = |items: &[Value], note| {
        citation(&Citation {
            id: String::new(),
            note,
            items: items.to_vec(),
        })
    };
    let start = document.citation_count();
    let mut note = 0;
    for item in items {
        note += 1;
        let position = item["position"].as_u64();
        let mut before = item.clone();
        if position == Some(IBID_WITH_LOCATOR) {
            before["locator"] = Value::Null;
        }
        if position > Some(0) {
            document.push_citation(citation(&[before], note))?;
        }
        if position < Some(IBID) {
            // A note without a citation ends every "ibid.".
            note += 1;
        }
    }
    document.push_citation(citation(items, note + 1))?;
    document.update()?;
    let last = document.citation_count() - 1;
    let text = document.citation(last).unwrap_or_default().to_owned();
    for _ in start..=last {
        document.remove_citation(start)?;
    }
    document.update()?;
    Ok(text)
}

/// Adds the published modules that the references need.
fn add_modules(style: &mut Style, dir: &Path, references: &[Reference]) -> Result<(), String> {
    let mut asked = BTreeSet::new();
    loop {
        let mut names = style.modules(None, references);
        names.retain(|name| asked.insert(name.clone()));
        if names.is_empty() {
            return Ok(());
        }
        for name in names {
            // Most jurisdictions have no module.
            if let Ok(xml) = std::fs::read(dir.join(format!("juris-{name}.csl"))) {
                let added = style.add_module(&name, &xml, &Limits::default());
                added.map_err(|e| format!("{name}: {e}"))?;
            }
        }
    }
}

/// Reads the settings of citeproc-js. The list of affixes has eight places for
/// each kind of field: a pair for transliterations, one for originals, one that
/// is not used, and one for translations.
fn multilingual(languages: &Value, affixes: &Value) -> Multilingual {
    let affix = |index: usize| affixes[index].as_str().map(str::to_owned);
    let versions = |kind: &str, row: usize| {
        let mut wanted = languages[kind].as_array().into_iter().flatten();
        let version = |name: Option<&str>| match name {
            Some("translit") => Version::Transliteration,
            Some("translat") => Version::Translation,
            _ => Version::Original,
        };
        let main = version(wanted.next().and_then(Value::as_str));
        let mut versions = Versions {
            main,
            ..Versions::default()
        };
        for name in wanted {
            let (slot, column) = match version(name.as_str()) {
                Version::Transliteration => (&mut versions.transliteration, 0),
                Version::Original => (&mut versions.original, 2),
                Version::Translation => (&mut versions.translation, 6),
            };
            let index = row * 8 + column;
            let pair = [affix(index), affix(index + 1)];
            *slot = Some(match pair {
                [None, None] => [" ".to_owned(), String::new()],
                pair => pair.map(Option::unwrap_or_default),
            });
        }
        versions
    };
    Multilingual {
        persons: versions("persons", 0),
        institutions: versions("institutions", 1),
        titles: versions("titles", 2),
        journals: versions("journals", 3),
        publishers: versions("publishers", 4),
        places: versions("places", 5),
        ..Multilingual::default()
    }
}

fn or_nothing(text: &str) -> &str {
    if text.is_empty() { NOTHING } else { text }
}

impl Engine for Citeprocx {
    fn render(&mut self, job: &mut Job) -> Result<Output, String> {
        let limits = Limits::default();
        let mut style = match StyleFile::parse(job.style.as_bytes(), &limits) {
            Ok(StyleFile::Independent(style)) => style,
            Ok(StyleFile::Dependent(_)) => return Err("dependent style".to_owned()),
            Err(e) => return Err(e.to_string()),
        };
        let wanted = style.locales(job.lang.as_deref());
        let files = wanted.iter().filter_map(|lang| job.locales.get(lang));
        let files = files.map(|xml| Locale::parse(xml.as_bytes(), &limits));
        let files: Vec<Locale> = files.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
        let files: Vec<&Locale> = files.iter().collect();
        let references = Reference::parse_all(mem::take(&mut job.items).as_bytes(), &limits);
        let references = references.map_err(|e| e.to_string())?;
        if let Some(dir) = self.modules.as_deref().filter(|_| job.modules) {
            add_modules(&mut style, dir, &references)?;
        }
        // Only citations without a document need them.
        let ids: Vec<String> = match job.work {
            Work::Clusters(..) => references.iter().map(|r| r.id().to_owned()).collect(),
            _ => Vec::new(),
        };
        let lang = job.lang.as_deref();
        let mut document = Document::new(&style, lang, &files, OutputFormat::Html, limits);
        let error = |e: citeprocx::Error| e.to_string();
        if let Some(json) = &job.abbreviations {
            let lists = Abbreviations::parse(json.as_bytes(), &Limits::default());
            document.set_abbreviations(lists.map_err(error)?);
        }
        if !job.languages.is_null() {
            document.set_multilingual(multilingual(&job.languages, &job.affixes));
        }
        document.add_references(references);

        let mut out = Output::default();
        let bibliography = match &job.work {
            Work::Clusters(clusters, bibliography) => {
                let all = ids.iter().map(String::as_str);
                document.set_uncited(all).map_err(error)?;
                document.update().map_err(error)?;
                for items in clusters {
                    if items.iter().any(|item| item["position"].as_u64() > Some(0)) {
                        let text = repeated(&mut document, items).map_err(error)?;
                        out.citations.push(or_nothing(&text).to_owned());
                        continue;
                    }
                    let single = Citation {
                        id: String::new(),
                        note: 0,
                        items: items.clone(),
                    };
                    let text = document
                        .render_citation(&citation(&single))
                        .map_err(error)?;
                    out.citations.push(or_nothing(&text).to_owned());
                }
                *bibliography
            }
            Work::Append(citations) => {
                for one in citations.iter() {
                    let new = citation(&one);
                    let start = Instant::now();
                    document.push_citation(new).map_err(error)?;
                    document.update().map_err(error)?;
                    out.append_us.push(start.elapsed().as_secs_f64() * 1e6);
                }
                out.citations = shown(&document);
                true
            }
            Work::Steps(steps, bibliography) => {
                self.whole(&mut document, final_document(steps).into_iter(), &mut out)?;
                *bibliography
            }
            Work::Document(citations) => {
                self.whole(&mut document, citations.iter(), &mut out)?;
                true
            }
        };
        if bibliography && style.has_bibliography() {
            const START: &str = "  <div class=\"csl-entry\">";
            const END: &str = "</div>\n";
            // Growing step by step would take up to twice the memory.
            let sizes = document
                .bibliography()
                .map(|entry| START.len() + or_nothing(entry.text).len() + END.len());
            let mut entries = String::with_capacity(sizes.sum::<usize>() + 100);
            let mut ids = job.entry_ids.then(Vec::new);
            entries += "<div class=\"csl-bib-body\">\n";
            // citeproc-js only marks empty entries if the numbers would show
            // that something is missing. citeprocx leaves this to the caller.
            let (_, section) = job.style.split_once("<bibliography").unwrap_or_default();
            let is_numeric = section.contains("citation-number");
            for entry in document.bibliography() {
                if entry.text.is_empty() && !is_numeric {
                    continue;
                }
                if let Some(ids) = &mut ids {
                    ids.push(entry.id.to_owned());
                }
                let text = or_nothing(entry.text);
                for part in [START, text, END] {
                    entries += part;
                }
            }
            out.bibliography = Some(entries + "</div>");
            out.entry_ids = ids;
        }
        Ok(out)
    }
}

impl Citeprocx {
    /// Renders all citations of a document with one update.
    fn whole(
        &self,
        document: &mut Document,
        citations: impl Iterator<Item = Citation>,
        out: &mut Output,
    ) -> Result<(), String> {
        for one in citations {
            let pushed = document.push_citation(citation(&one));
            pushed.map_err(|e| e.to_string())?;
        }
        document.update().map_err(|e| e.to_string())?;
        out.citations = shown(document);
        Ok(())
    }
}

/// The texts of all citations.
fn shown(document: &Document) -> Vec<String> {
    let texts = (0..document.citation_count()).map(|i| document.citation(i).unwrap_or_default());
    texts.map(|text| or_nothing(text).to_owned()).collect()
}

fn main() {
    // The first argument is the directory with the locales.
    let modules = std::env::args_os().nth(2).map(PathBuf::from);
    serve(Citeprocx { modules });
}
