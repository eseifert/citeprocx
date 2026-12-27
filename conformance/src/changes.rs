//! Lists how the rendered texts differ from an older version of citeprocx.
//!
//! The cases in `corpus` say what was changed on purpose and why. Their
//! references show in how many styles this matters. The sample and random
//! documents are there for changes that nobody has intended.

use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::corpus::{self, Case};
use crate::difference::{Place, Texts, differences};
use crate::document::{Document, read_style};
use crate::engine::{Paths, Spec};
use crate::reduce::{BATCH, Engines, compare};
use crate::{build_adapter, fetch, names_in, random, read_json, run, save, workers};

type Result<T> = std::result::Result<T, String>;

/// For the random documents. Another number would find other differences.
const SEED: u64 = 1;
/// For so many kinds of differences in these documents a small one is made.
const KINDS: usize = 40;
/// Styles for the examples, if they show a change.
const KNOWN: [&str; 5] = [
    "apa",
    "chicago-author-date",
    "ieee",
    "nature",
    "elsevier-harvard",
];

/// Unpacks an older version with its own adapter and locales, because both
/// decide what an application gets.
fn older(paths: &Paths, commit: &str) -> Result<Paths> {
    let old = Paths::below(paths.engines.join(format!("citeprocx-{commit}")));
    std::fs::create_dir_all(&old.root).map_err(|e| e.to_string())?;
    // All files get the time of the commit, so cargo builds them only once.
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(&paths.root)
        .args(["archive", "--format=tar", commit])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start git: {e}"))?;
    let tar = archive.stdout.take().ok_or("no output of git")?;
    run(Command::new("tar").arg("-xC").arg(&old.root).stdin(tar))?;
    if !archive.wait().is_ok_and(|status| status.success()) {
        return Err("git archive failed".to_owned());
    }
    fetch(&old, |name, commit| {
        let head = old.upstream.join(name).join(".git/HEAD");
        let is_there = std::fs::read_to_string(head).is_ok_and(|head| head.trim() == commit);
        ["locales", "csl-m-modules"].contains(&name) && !is_there
    })?;
    Ok(old)
}

fn commit(paths: &Paths, revision: &str) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(&paths.root)
        .args(["rev-parse", "--short=12", "--verify", "--quiet"])
        .arg(format!("{revision}^{{commit}}"))
        .output()
        .map_err(|e| format!("cannot start git: {e}"))?;
    let commit = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    match output.status.success() && commit.chars().all(|c| c.is_ascii_hexdigit()) {
        true => Ok(commit),
        false => Err(format!("there is no version {revision}")),
    }
}

/// The names of all styles with their directories, as `read_style` takes them.
fn styles(paths: &Paths) -> Result<Vec<String>> {
    let mut styles = names_in(&paths.upstream.join("styles"), ".csl")?;
    let csl_m = names_in(&paths.upstream.join("csl-m-styles"), ".csl")?;
    styles.extend(csl_m.iter().map(|name| format!("csl-m-styles/{name}")));
    Ok(styles)
}

/// The sample document in all styles, and a random one in each.
fn documents(paths: &Paths, styles: &[String]) -> Result<Vec<Document>> {
    let mut documents = random::documents(paths, false, SEED, usize::MAX, None)?;
    documents.extend(random::documents(paths, true, SEED, usize::MAX, None)?);
    let read = |name: &str| read_json(&paths.root.join("conformance/data").join(name));
    let (sample, legal) = (read("sample.json")?, read("legal.json")?);
    for style in styles {
        let sample = if style.contains('/') { &legal } else { &sample };
        let list = |key: &str| sample[key].as_array().into_iter().flatten().cloned();
        let cites = |citation: Value| citation.as_array().cloned().unwrap_or_default();
        documents.push(Document {
            style: style.clone(),
            xml: read_style(paths, &paths.root, style)?,
            lang: None,
            items: list("items").collect(),
            citations: list("citations").map(cites).collect(),
            notes: None,
        });
    }
    Ok(documents)
}

/// The references of a case as whole articles and books, because most styles
/// would not show a field that stands alone. A name and a year are only added
/// if the case is not about them. Each reference gets others, so that there is
/// nothing to tell apart.
fn references(case: &Case, article: &Value, book: &Value) -> Vec<Value> {
    const NAMES: [&str; 8] = [
        "Barker", "Dalman", "Holm", "Kelner", "Norby", "Quist", "Torwick", "Walden",
    ];
    let mut all = Vec::new();
    let items = case.items.as_array().map_or(&[][..], Vec::as_slice);
    let words = |c: char| !c.is_alphanumeric() && c != '-';
    let is_about = |key: &str| case.style.split(words).any(|word| word == key);
    for item in items {
        // A book is what the cases have if their type does not matter.
        let bases = match item["type"] == "book" {
            true => vec![(article, &article["type"]), (book, &book["type"])],
            false => vec![(article, &item["type"])],
        };
        for (base, kind) in bases {
            let n = all.len();
            let mut whole = base.clone();
            whole["author"] = json!([{ "family": NAMES[n % NAMES.len()], "given": "Ada" }]);
            whole["issued"] = json!({ "date-parts": [[1980 + n]] });
            if let Some(whole) = whole.as_object_mut() {
                whole.retain(|key, _| {
                    !["author", "issued"].contains(&key.as_str()) || !is_about(key)
                });
            }
            for (key, value) in item.as_object().into_iter().flatten() {
                whole[key] = value.clone();
            }
            whole["type"] = kind.clone();
            whole["id"] = format!("r{n}").into();
            all.push(whole);
        }
    }
    all
}

/// The shortest text of each style that differs for the references of a case.
type Change = BTreeMap<String, Texts>;

/// Renders the references of the cases in all styles.
fn survey(
    paths: &Paths,
    engines: &mut Engines,
    styles: &[String],
    cases: &[&Case],
) -> Result<Vec<Change>> {
    let sample = read_json(&paths.root.join("conformance/data/sample.json"))?;
    let item = |id: &str| {
        let mut items = sample["items"].as_array().into_iter().flatten();
        items
            .find(|item| item["id"] == id)
            .ok_or("the sample has changed")
    };
    let (article, book) = (item("article")?, item("book")?);
    let references = cases.iter().map(|case| references(case, article, book));
    let references: Vec<Vec<Value>> = references.collect();
    let mut changes = vec![Change::new(); cases.len()];
    for styles in styles.chunks(BATCH.div_ceil(cases.len().max(1))) {
        let mut documents = Vec::new();
        for style in styles {
            let xml = read_style(paths, &paths.root, style)?;
            documents.extend(references.iter().map(|items| {
                Document {
                    xml: xml.clone(),
                    style: style.clone(),
                    lang: None,
                    items: items.clone(),
                    citations: items
                        .iter()
                        .map(|item| vec![json!({ "id": item["id"] })])
                        .collect(),
                    notes: None,
                }
            }));
        }
        let jobs: Vec<Value> = documents.iter().map(Document::job).collect();
        let indexes = (0..cases.len()).cycle();
        for ((document, index), (old, new)) in documents.iter().zip(indexes).zip(engines.ask(&jobs))
        {
            let places = (0..document.items.len()).map(Place::Citation);
            let places = places.chain([Place::Bibliography]);
            let found = places.flat_map(|place| differences(place, &old, &new));
            let shortest = found.min_by_key(|found| found.texts.0.len() + found.texts.1.len());
            if let Some(found) = shortest {
                changes[index].insert(document.style.clone(), found.texts);
            }
        }
    }
    Ok(changes)
}

/// The text of a style that many readers know, or else the shortest one.
fn example(change: &Change) -> Option<(&str, &Texts)> {
    let known = KNOWN.iter().find_map(|style| change.get_key_value(*style));
    let shortest = || {
        change
            .iter()
            .min_by_key(|(_, texts)| texts.0.len() + texts.1.len())
    };
    known
        .or_else(shortest)
        .map(|(style, texts)| (style.as_str(), texts))
}

/// A text as a reader sees it, without the markup if that is the same.
fn visible(texts: &Texts) -> Texts {
    let plain = |text: &str| {
        let mut out = String::new();
        let mut is_tag = false;
        for c in text.chars() {
            match c {
                '<' => is_tag = true,
                '>' if is_tag => is_tag = false,
                c if !is_tag => out.push(c),
                _ => {}
            }
        }
        let signs = [("&#60;", "<"), ("&lt;", "<"), ("&#62;", ">"), ("&gt;", ">")];
        // An ampersand is one already.
        signs
            .iter()
            .fold(out, |out, (entity, sign)| out.replace(entity, sign))
    };
    let both = (plain(&texts.0), plain(&texts.1));
    if both.0 == both.1 {
        texts.clone()
    } else {
        both
    }
}

/// The part of two texts around their difference.
fn part(texts: &Texts) -> Texts {
    const AROUND: usize = 25;
    let [a, b]: [Vec<char>; 2] = [&texts.0, &texts.1].map(|text| text.chars().collect());
    let same = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let rest = a.len().min(b.len()) - same;
    let end = a.iter().rev().zip(b.iter().rev()).take(rest);
    let end = end.take_while(|(a, b)| a == b).count();
    let cut = |text: &[char]| {
        let mut start = same.saturating_sub(AROUND);
        while start > 0 && text[start - 1].is_alphanumeric() {
            start -= 1;
        }
        let mut stop = (text.len() - end + AROUND).min(text.len());
        while stop < text.len() && text[stop].is_alphanumeric() {
            stop += 1;
        }
        let part: String = text[start..stop].iter().collect();
        let [before, behind] = [start > 0, stop < text.len()].map(|cut| if cut { "…" } else { "" });
        format!("{before}{}{behind}", part.trim())
    };
    (cut(&a), cut(&b))
}

/// The cells of a table for two texts.
fn cells(texts: &Texts) -> String {
    let (before, after) = part(&visible(texts));
    let cell = |text: &str| match text {
        "" => "nothing".to_owned(),
        text => format!(
            "`{}`",
            text.replace('|', "\\|")
                .replace('`', "'")
                .replace('\n', " ")
        ),
    };
    format!("{} | {}", cell(&before), cell(&after))
}

pub fn list(paths: &Paths, revision: &str) -> Result<()> {
    let commit = commit(paths, revision)?;
    let old = older(paths, &commit)?;
    run(&mut build_adapter(&old, "citeprocx", workers()))?;
    run(&mut build_adapter(paths, "citeprocx", workers()))?;
    let specs = [
        Spec::find("citeprocx", &old)?,
        Spec::find("citeprocx", paths)?,
    ];
    let styles = styles(paths)?;
    let cases = corpus::all(paths)?;

    let mut engines = Engines::new(&specs);
    let own = engines.ask(&cases.iter().map(Case::job).collect::<Vec<_>>());
    // The text of each case whose answer has changed.
    let mut changed = Vec::new();
    for (case, (old, new)) in cases.iter().zip(&own) {
        let places = (0..case.len())
            .map(Place::Citation)
            .chain([Place::Bibliography]);
        let mut found = places.flat_map(|place| differences(place, old, new));
        changed.extend(found.next().map(|found| (case, found.texts)));
    }
    let only: Vec<&Case> = changed.iter().map(|(case, _)| *case).collect();
    let changes = survey(paths, &mut engines, &styles, &only)?;
    let mut rows = Vec::new();
    for ((case, own), change) in changed.iter().zip(&changes) {
        let (style, texts) = example(change).unwrap_or(("", own));
        let style = match style {
            "" => "only the test".to_owned(),
            style => format!("`{style}`"),
        };
        let row = format!("{} | {style} | {}", cells(texts), case.why);
        rows.push((change.len(), format!("{row} (`{}`)", case.name)));
    }
    rows.sort_by_key(|(styles, _)| std::cmp::Reverse(*styles));
    println!("| Styles | Before | After | Example | Reason |\n|---|---|---|---|---|");
    for (styles, row) in rows {
        println!("| {styles} | {row} |");
    }

    let (counts, findings) = compare(&specs, &documents(paths, &styles)?, KINDS);
    println!(
        "\nIn all {} styles, {} of {} citations and {} of {} bibliographies of the sample and \
         random documents differ, in {} kinds. Look for the reason of each:\n",
        styles.len(),
        counts.citations.0,
        counts.citations.1,
        counts.bibliographies.0,
        counts.bibliographies.1,
        counts.kinds
    );
    println!("| Styles | Before | After | Example |\n|---|---|---|---|");
    let mut details = Vec::new();
    for finding in findings {
        println!(
            "| {} | {} | `{}` |",
            finding.styles,
            cells(&finding.texts),
            finding.document.style
        );
        details.push(json!({
            "kind": finding.kind,
            "styles": finding.styles,
            "before": finding.texts.0,
            "after": finding.texts.1,
            "document": finding.document.to_json(),
        }));
    }
    save(paths, "changes", &commit, &details.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(before: &str, after: &str) -> String {
        super::cells(&(before.to_owned(), after.to_owned()))
    }

    #[test]
    fn shows_the_text_around_a_difference() {
        let title = "The grammar of maps: An introduction to harbours and tides";
        assert_eq!(
            cells(
                &format!("{title}, p. 1-5. {title}"),
                &format!("{title}, pp. 1–5. {title}")
            ),
            "`…introduction to harbours and tides, p. 1-5. The grammar of maps: An…` | \
             `…introduction to harbours and tides, pp. 1–5. The grammar of maps: An…`"
        );
        assert_eq!(cells("", "Doe"), "nothing | `Doe`");
        assert_eq!(cells("aa", "aaa"), "`aa` | `aaa`");
        assert_eq!(cells("a|b", "`a`"), "`a\\|b` | `'a'`");
    }

    #[test]
    fn shows_markup_only_if_it_differs() {
        assert_eq!(
            cells("<i>A</i> &lt; b", "<i>A</i> &lt; c"),
            "`A < b` | `A < c`"
        );
        assert_eq!(cells("<i>A</i>", "<b>A</b>"), "`<i>A</i>` | `<b>A</b>`");
    }

    #[test]
    fn completes_the_references_of_a_case() {
        let cases = corpus::all(&Paths::new()).unwrap();
        let case = |name: &str| cases.iter().find(|case| case.name == name).unwrap();
        let article = json!({ "type": "article-journal", "volume": "3" });
        let book = json!({ "type": "book", "edition": "2" });
        let all = references(case("textcase_TitleInCapitals"), &article, &book);
        assert_eq!(
            (&all[0]["title"], &all[0]["volume"]),
            (&json!("PLOS ONE"), &json!("3"))
        );
        assert_eq!(
            (&all[1]["title"], &all[1]["edition"]),
            (&json!("PLOS ONE"), &json!("2"))
        );
        assert_ne!(all[0]["author"], all[1]["author"]);
        let all = references(case("data_TypesOfCrossref"), &article, &book);
        assert_eq!(all[0]["type"], "journal-article");
        // The other references of this case have no date on purpose.
        let all = references(case("dates_NoDateWithAnEmptyOriginalDate"), &article, &book);
        assert!(all.iter().any(|item| item["issued"].is_null()));
    }
}
