//! Line protocol between the conformance runner and an engine under test.
//!
//! The runner writes one JSON job per line to the adapter's standard input and
//! reads one JSON answer per line. A panic inside an engine becomes an error
//! answer, so one bad case does not end the run.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use serde_json::value::RawValue;
pub use serde_json::{Value, json};

/// One citation of a document.
#[derive(Clone, Debug)]
pub struct Citation {
    pub id: String,
    pub note: u32,
    pub items: Vec<Value>,
}

impl Citation {
    fn read(value: &Value, index: usize) -> Self {
        Citation {
            id: text(&value["citationID"]).unwrap_or_else(|| format!("citation-{index}")),
            note: value["properties"]["noteIndex"].as_u64().unwrap_or(0) as u32,
            items: value["citationItems"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
        }
    }
}

/// The citations of a document as a JSON array. They stay text until an engine
/// asks for them, because all of them would count as the memory of the engine.
#[derive(Clone, Debug)]
pub struct Citations(String);

impl Citations {
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Citation> {
        let all: Vec<&RawValue> = serde_json::from_str(&self.0).unwrap_or_default();
        all.into_iter().enumerate().map(|(index, raw)| {
            let value = serde_json::from_str(raw.get()).unwrap_or_default();
            Citation::read(&value, index)
        })
    }
}

/// One editing step: a citation, and the citations before and after it.
#[derive(Clone, Debug)]
pub struct Step {
    pub citation: Citation,
    pub before: Vec<(String, u32)>,
    pub after: Vec<(String, u32)>,
}

/// What to render.
#[derive(Clone, Debug)]
pub enum Work {
    /// Citations with no document context. The flag asks for the bibliography.
    Clusters(Vec<Vec<Value>>, bool),
    /// Editing steps, as a word processor would send them.
    Steps(Vec<Step>, bool),
    /// A whole document at once, always with its bibliography.
    Document(Citations),
    /// A whole document, one appended citation at a time.
    Append(Citations),
}

pub struct Job {
    pub style: String,
    /// The references as a JSON array. It stays text, because every engine has
    /// its own types, and another copy would count as the memory of the engine.
    /// For the same reason, an engine takes it out and drops it when it is read.
    pub items: String,
    /// The language that the user has chosen for the document, if any. The
    /// adapters of citeprocx and citeproc-js use it instead of the one of the
    /// style. The others ignore it.
    pub lang: Option<String>,
    /// Locale files by their language: American English, and all with the
    /// language of the style or of the document.
    pub locales: HashMap<String, String>,
    /// CSL-M: whether modules for jurisdictions may be used.
    pub modules: bool,
    /// Lists of short forms as JSON.
    pub abbreviations: Option<String>,
    /// CSL-M: which versions of translated fields are shown, as for
    /// `setLangPrefsForCites` of citeproc-js.
    pub languages: Value,
    /// CSL-M: the texts around additional versions, as for
    /// `setLangPrefsForCiteAffixes`.
    pub affixes: Value,
    /// Whether the answer should name the references of the entries. They would
    /// count as the memory of the engine.
    pub entry_ids: bool,
    pub work: Work,
}

#[derive(Default)]
pub struct Output {
    /// The text of each citation, in document order.
    pub citations: Vec<String>,
    /// Which citations the last step changed. Batch engines leave this empty.
    pub updated: Option<Vec<bool>>,
    pub bibliography: Option<String>,
    /// The id of the reference of each entry, if the job asks for them.
    pub entry_ids: Option<Vec<String>>,
    /// Time of each appended citation in microseconds.
    pub append_us: Vec<f64>,
}

pub trait Engine {
    fn render(&mut self, job: &mut Job) -> Result<Output, String>;
}

/// The text of a JSON string or number.
pub fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// The document that a series of editing steps ends with, for engines that
/// can only render whole documents.
pub fn final_document(steps: &[Step]) -> Vec<Citation> {
    let Some(last) = steps.last() else {
        return Vec::new();
    };
    let order = last
        .before
        .iter()
        .cloned()
        .chain([(last.citation.id.clone(), last.citation.note)])
        .chain(last.after.iter().cloned());
    order
        .filter_map(|(id, note)| {
            let step = steps.iter().rev().find(|s| s.citation.id == id)?;
            Some(Citation {
                note,
                ..step.citation.clone()
            })
        })
        .collect()
}

fn read_job(line: &str) -> Result<Job, String> {
    let fields: BTreeMap<String, &RawValue> =
        serde_json::from_str(line).map_err(|e| e.to_string())?;
    let field = |key: &str| {
        let field = fields.get(key).map(|raw| serde_json::from_str(raw.get()));
        field.transpose().map_err(|e| format!("{key}: {e}"))
    };
    let field = |key: &str| Ok::<Value, String>(field(key)?.unwrap_or_default());
    let raw = |key: &str| fields.get(key).map_or("[]", |raw| raw.get()).to_owned();
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let bibliography = field("bibliography")?.as_bool().unwrap_or(false);
    let context = |v: &Value| {
        list(v)
            .iter()
            .map(|p| {
                (
                    text(&p[0]).unwrap_or_default(),
                    p[1].as_u64().unwrap_or(0) as u32,
                )
            })
            .collect::<Vec<_>>()
    };
    let work = match field("work")?.as_str() {
        Some("clusters") => Work::Clusters(
            list(&field("citations")?).iter().map(list).collect(),
            bibliography,
        ),
        Some("steps") => Work::Steps(
            list(&field("citations")?)
                .iter()
                .enumerate()
                .map(|(i, s)| Step {
                    citation: Citation::read(&s[0], i),
                    before: context(&s[1]),
                    after: context(&s[2]),
                })
                .collect(),
            bibliography,
        ),
        Some(kind @ ("document" | "append")) => {
            let citations = Citations(raw("citations"));
            if kind == "append" {
                Work::Append(citations)
            } else {
                Work::Document(citations)
            }
        }
        other => return Err(format!("unknown work {other:?}")),
    };
    let abbreviations = fields.get("abbreviations").map(|raw| raw.get().to_owned());
    let style = field("style")?.as_str().unwrap_or_default().to_owned();
    let lang = text(&field("lang")?);
    Ok(Job {
        locales: read_locales(&style, lang.as_deref()),
        lang,
        style,
        items: raw("items"),
        modules: field("modules")?.as_bool().unwrap_or(false),
        abbreviations: abbreviations.filter(|json| json != "null"),
        languages: field("languages")?,
        affixes: field("affixes")?,
        entry_ids: field("entry_ids")?.as_bool().unwrap_or(false),
        work,
    })
}

/// Answers jobs until standard input ends.
pub fn serve(mut engine: impl Engine) {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let start = Instant::now();
        let mut elapsed = 0.0;
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut job = read_job(&line)?;
            drop(line);
            let start = Instant::now();
            let output = engine.render(&mut job);
            elapsed = start.elapsed().as_secs_f64() * 1e6;
            output
        }));
        if elapsed == 0.0 {
            elapsed = start.elapsed().as_secs_f64() * 1e6;
        }
        let answer = match result {
            // The texts are moved, as a copy would count for the engine.
            Ok(Ok(o)) => json!({
                "citations": Value::Array(o.citations.into_iter().map(Value::from).collect()),
                "updated": o.updated,
                "bibliography": o.bibliography.map_or(Value::Null, Value::from),
                "entry_ids": o.entry_ids,
                "append_us": o.append_us,
                "elapsed_us": elapsed,
            }),
            Ok(Err(e)) => json!({ "error": e }),
            Err(p) => {
                let message = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                json!({ "error": format!("panic: {message}") })
            }
        };
        if writeln!(out, "{answer}")
            .and_then(|()| out.flush())
            .is_err()
        {
            break;
        }
    }
}

/// Reads the locale files that a style can need from the directory in the first
/// argument.
fn read_locales(style: &str, lang: Option<&str>) -> HashMap<String, String> {
    let dir = std::env::args().nth(1).expect("locale directory");
    let (_, behind) = style.split_once("default-locale=").unwrap_or_default();
    let default = behind.split(['"', '\'']).nth(1).unwrap_or_default();
    let language = |tag: &str| tag.split('-').next().unwrap_or_default().to_owned();
    // Layouts and conditions of CSL-M can be for other languages.
    let lists = style.split(" locale=").skip(1);
    let lists = lists.filter_map(|behind| behind.split(['"', '\'']).nth(1));
    let mut wanted: Vec<String> = lists
        .flat_map(str::split_whitespace)
        .map(language)
        .collect();
    wanted.push(language(lang.unwrap_or(default)));
    let mut locales = HashMap::new();
    for entry in std::fs::read_dir(dir).expect("locale directory").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let tag = name.strip_prefix("locales-");
        if let Some(tag) = tag.and_then(|n| n.strip_suffix(".xml"))
            && (tag == "en-US" || wanted.contains(&language(tag)))
        {
            let xml = std::fs::read_to_string(entry.path()).expect("locale file");
            locales.insert(tag.to_owned(), xml);
        }
    }
    locales
}
