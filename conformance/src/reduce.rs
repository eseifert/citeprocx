//! Shows how an engine renders documents differently than citeproc-js.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::difference::{Place, differences};
use crate::document::Document;
use crate::engine::{Paths, Process, Spec, ask_with};
use crate::{save, workers};

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug)]
struct Case {
    document: Document,
    place: Place,
    kind: String,
}

/// Runs citeproc-js and another engine.
struct Engines {
    js: Vec<Process>,
    other: Vec<Process>,
}

impl Engines {
    fn new(paths: &Paths, engine: &str) -> Result<Self> {
        let start = |name: &str| -> Result<Vec<Process>> {
            let spec = Spec::find(name, paths)?;
            Ok((0..workers()).map(|_| Process::new(spec.clone())).collect())
        };
        Ok(Engines {
            js: start("citeproc-js")?,
            other: start(engine)?,
        })
    }

    fn ask(&mut self, jobs: &[Value]) -> Vec<(Value, Value)> {
        let timeout = Duration::from_secs(20);
        let js = ask_with(&mut self.js, jobs, timeout);
        js.into_iter()
            .zip(ask_with(&mut self.other, jobs, timeout))
            .collect()
    }
}

/// Compares documents and prints one for each of the most common kinds of
/// differences.
pub fn report(paths: &Paths, engine: &str, documents: &[Document], most: usize) -> Result<()> {
    let mut engines = Engines::new(paths, engine)?;
    let jobs: Vec<Value> = documents.iter().map(Document::job).collect();
    let answers = engines.ask(&jobs);
    let mut kinds: BTreeMap<String, (BTreeSet<&str>, Case)> = BTreeMap::new();
    let mut counts = [(0, 0); 2];
    for (document, (js, other)) in documents.iter().zip(&answers) {
        let citations = (0..document.citations.len()).map(Place::Citation);
        for place in citations.chain([Place::Bibliography]) {
            let found = differences(place, js, other);
            let count = &mut counts[usize::from(place == Place::Bibliography)];
            count.1 += 1;
            count.0 += usize::from(!found.is_empty());
            for (kind, _) in found {
                let case = || Case {
                    document: document.clone(),
                    place,
                    kind: kind.clone(),
                };
                let entry = kinds.entry(kind.clone());
                let (styles, _) = entry.or_insert_with(|| (BTreeSet::new(), case()));
                styles.insert(&document.style);
            }
        }
    }
    let [cites, bibliographies] = counts;
    println!(
        "{} of {} citations and {} of {} bibliographies differ, in {} kinds",
        cites.0,
        cites.1,
        bibliographies.0,
        bibliographies.1,
        kinds.len()
    );
    let mut kinds: Vec<(usize, Case)> = kinds
        .into_values()
        .map(|(styles, case)| (styles.len(), case))
        .collect();
    kinds.sort_by_key(|(styles, _)| std::cmp::Reverse(*styles));
    kinds.truncate(most);
    let (styles, cases): (Vec<usize>, Vec<Case>) = kinds.into_iter().unzip();

    let jobs: Vec<Value> = cases.iter().map(|case| case.document.job()).collect();
    let mut all = Vec::new();
    for ((case, styles), (js, other)) in cases.iter().zip(styles).zip(engines.ask(&jobs)) {
        let mut found = differences(case.place, &js, &other).into_iter();
        let texts = found.find(|(kind, _)| *kind == case.kind);
        let (_, (js, other)) = texts.unwrap_or_default();
        let document = case.document.to_json();
        let count = match documents.len() {
            1 => String::new(),
            _ => format!(" in {styles} styles"),
        };
        println!(
            "\n--- {}{count}\nciteproc-js: {js}\n{:13}{other}\n{document}",
            case.kind,
            format!("{engine}:")
        );
        all.push(json!({
            "kind": case.kind,
            "styles": styles,
            "citeproc-js": js,
            "actual": other,
            "document": document,
        }));
    }
    save(paths, "reduce", engine, &Value::Array(all))
}

/// Shows the differences in the document of a file.
pub fn run(paths: &Paths, engine: &str, file: &str) -> Result<()> {
    let document = Document::read(paths, Path::new(file))?;
    report(paths, engine, &[document], usize::MAX)
}
