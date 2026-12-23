//! Reads the fixture format of the CSL test suite.

use std::collections::HashMap;
use std::path::Path;

use serde_json::{Value, json};

#[derive(Debug)]
pub struct Fixture {
    pub name: String,
    pub bibliography: bool,
    pub expected: String,
    pub job: Value,
    /// The expected text marks which citations the last edit changed.
    pub steps: bool,
}

/// Splits a fixture into its sections. Text between sections is a comment.
fn sections(source: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let mut open: Option<(String, Vec<&str>)> = None;
    for line in source.trim_start_matches('\u{feff}').lines() {
        let tag = |start: &str, end: &str| {
            let inner = line.trim_end().strip_prefix(start)?;
            // One fixture leaves out the closing arrows.
            let inner = inner
                .strip_suffix(end)
                .or_else(|| inner.strip_suffix('='))?;
            let name = inner.trim_matches('=').trim();
            let plain = |c: char| c.is_ascii_uppercase() || c == '-';
            (!name.is_empty() && name.chars().all(plain)).then(|| name.to_owned())
        };
        match &mut open {
            None => open = tag(">>=", "=>>").map(|name| (name, Vec::new())),
            Some((name, lines)) => {
                if tag("<<=", "=<<").as_ref() == Some(name) {
                    found.insert(name.clone(), lines.join("\n").trim().to_owned());
                    open = None;
                } else {
                    lines.push(line);
                }
            }
        }
    }
    found
}

/// Sections that only tests of CSL-M have, and their names in a job.
const CONTEXT: [(&str, &str); 4] = [
    ("ABBREVIATIONS", "abbreviations"),
    ("OPTIONS", "options"),
    ("LANGPARAMS", "languages"),
    ("MULTIAFFIX", "affixes"),
];

/// Which versions of a field the tests of CSL-M expect if they do not say it.
/// The files do not mention it, but citeproc-js only gives their results with
/// such a setting.
fn usual_languages() -> Value {
    json!({
        "persons": ["translit"],
        "institutions": ["translit"],
        "titles": ["translit", "translat"],
        "journals": ["translit"],
        "publishers": ["translat"],
        "places": ["translat"],
    })
}

/// Whether the style of a fixture is written in CSL-M.
pub fn is_csl_m(source: &str) -> bool {
    source.contains("version=\"1.1mlz1\"")
}

pub fn parse(name: &str, source: &str) -> Result<Fixture, String> {
    let sections = sections(source);
    let get = |key: &str| sections.get(key).ok_or(format!("{name}: no section {key}"));
    let json = |key: &str| -> Result<Option<Value>, String> {
        sections
            .get(key)
            .map(|s| serde_json::from_str(s).map_err(|e| format!("{name}: {key}: {e}")))
            .transpose()
    };
    let mode = get("MODE")?.as_str();
    let bibliography = match mode {
        "citation" | "citation-nojuris" => false,
        "bibliography" => true,
        other => return Err(format!("{name}: unknown mode {other}")),
    };
    for key in ["BIBENTRIES", "BIBSECTION"] {
        if sections.contains_key(key) {
            return Err(format!("{name}: section {key} is not supported yet"));
        }
    }
    let mut job = json!({ "modules": mode != "citation-nojuris" });
    for (section, key) in CONTEXT {
        if let Some(value) = json(section)? {
            job[key] = value;
        }
    }
    if is_csl_m(source) && job["languages"].is_null() {
        job["languages"] = usual_languages();
    }
    let mut items = json("INPUT")?.ok_or(format!("{name}: no section INPUT"))?;
    // A few fixtures leave out the id, which no engine accepts.
    for (i, item) in items.as_array_mut().into_iter().flatten().enumerate() {
        if item.get("id").is_none_or(Value::is_null) {
            item["id"] = json!(format!("item-{i}"));
        }
    }
    let steps = json("CITATIONS")?;
    let clusters = json("CITATION-ITEMS")?;
    // A citation test without citations cites every item once, together.
    let all = || {
        let cites: Vec<Value> = items
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| json!({ "id": i["id"] }))
            .collect();
        if bibliography {
            json!([])
        } else {
            json!([cites])
        }
    };
    let work = if steps.is_some() { "steps" } else { "clusters" };
    let is_steps = steps.is_some();
    let citations = steps.or(clusters).unwrap_or_else(all);
    job["work"] = json!(work);
    job["style"] = json!(get("CSL")?);
    job["items"] = items;
    job["citations"] = citations;
    job["bibliography"] = json!(bibliography);
    Ok(Fixture {
        name: name.to_owned(),
        bibliography,
        expected: get("RESULT")?.clone(),
        steps: is_steps && !bibliography,
        job,
    })
}

/// Reads every fixture of a directory whose source is wanted, sorted by name.
pub fn read_all(dir: &Path, is_wanted: fn(&str) -> bool) -> Result<Vec<Fixture>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut fixtures = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "txt") {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let source = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
            if is_wanted(&source) {
                fixtures.push(parse(&name, &source)?);
            }
        }
    }
    fixtures.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(fixtures)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = ">>===== MODE =====>>\ncitation\n<<===== MODE =====<<\n\
        a comment\n>>== RESULT ==>>\nOne\n<<= not a tag\nTwo\n<<== RESULT ==<<\n\
        >>===== CSL =====>>\n<style/>\n<<===== CSL =====<<\n\
        >>===== INPUT =====>>\n[{\"id\": 1}, {\"id\": \"b\"}]\n<<===== INPUT =====<<\n";

    #[test]
    fn reads_sections_with_any_number_of_equal_signs() {
        let f = parse("sample", SAMPLE).unwrap();
        assert_eq!(f.expected, "One\n<<= not a tag\nTwo");
        assert_eq!(f.job["style"], "<style/>");
    }

    #[test]
    fn accepts_a_byte_order_mark_and_missing_arrows() {
        let source = format!("\u{feff}{SAMPLE}").replace("== RESULT ==>>", "== RESULT ==");
        assert_eq!(
            parse("sample", &source).unwrap().expected,
            "One\n<<= not a tag\nTwo"
        );
    }

    #[test]
    fn cites_all_items_together_by_default() {
        let f = parse("sample", SAMPLE).unwrap();
        assert_eq!(f.job["citations"], json!([[{ "id": 1 }, { "id": "b" }]]));
        assert_eq!(f.job["work"], "clusters");
    }

    #[test]
    fn fills_in_missing_ids() {
        let f = parse("sample", &SAMPLE.replace("{\"id\": 1}", "{}")).unwrap();
        assert_eq!(f.job["citations"][0][0]["id"], "item-0");
        assert_eq!(f.job["items"][0]["id"], "item-0");
    }

    #[test]
    fn rejects_sections_it_would_have_to_ignore() {
        let source = format!("{SAMPLE}>>== BIBSECTION ==>>\n{{}}\n<<== BIBSECTION ==<<\n");
        assert!(parse("sample", &source).is_err());
    }

    #[test]
    fn passes_on_what_belongs_to_csl_m() {
        let source = format!("{SAMPLE}>>== OPTIONS ==>>\n{{\"a\": true}}\n<<== OPTIONS ==<<\n");
        let job = parse("sample", &source).unwrap().job;
        assert_eq!(job["options"], json!({ "a": true }));
        assert_eq!(job["modules"], json!(true));
        assert!(job["languages"].is_null());
        let csl_m = source.replace("<style/>", "<style version=\"1.1mlz1\"/>");
        let job = parse("sample", &csl_m).unwrap().job;
        assert_eq!(job["languages"], usual_languages());
        let source = source.replace("\ncitation\n", "\ncitation-nojuris\n");
        assert_eq!(
            parse("sample", &source).unwrap().job["modules"],
            json!(false)
        );
    }
}
