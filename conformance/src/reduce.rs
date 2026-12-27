//! Makes a document that two engines render differently as small as possible,
//! so that the reason for the difference can be seen.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::difference::{Difference, Place, Texts, differences};
use crate::document::Document;
use crate::engine::{Paths, Process, Spec, ask_with};
use crate::{save, workers};

type Result<T> = std::result::Result<T, String>;

/// What can be left out of a document.
#[derive(Clone, Debug, PartialEq)]
enum Part {
    Citation(usize),
    /// A reference with all its cites.
    Item(usize),
    Field(usize, String),
    /// One name of a list, or another element of a field.
    Element(usize, String, usize),
    /// Month and day of a date, and the end of a range.
    Details(usize, String),
    /// A field of a cite, such as `locator`.
    CiteField(usize, usize, String),
    /// The numbers of the notes, so that each citation has one of its own.
    Notes,
}

#[derive(Clone, Debug)]
struct Case {
    document: Document,
    place: Place,
    kind: String,
    /// The ids of the references whose entries show the difference.
    entries: Vec<String>,
}

impl Document {
    /// Whole citations and references. Most of a document goes with these.
    fn large_parts(&self, place: Place) -> Vec<Part> {
        let citations = (0..self.citations.len()).filter(|&i| place != Place::Citation(i));
        let citations = citations.map(Part::Citation);
        citations
            .chain((0..self.items.len()).map(Part::Item))
            .collect()
    }

    /// The details of the references and cites that are left.
    fn small_parts(&self) -> Vec<Part> {
        let mut parts: Vec<Part> = self.notes.iter().map(|_| Part::Notes).collect();
        for (i, item) in self.items.iter().enumerate() {
            for (key, value) in item.as_object().into_iter().flatten() {
                if key == "id" || key == "type" {
                    continue;
                }
                parts.push(Part::Field(i, key.clone()));
                if let Some(list) = value.as_array().filter(|list| list.len() > 1) {
                    parts.extend((0..list.len()).map(|n| Part::Element(i, key.clone(), n)));
                }
                let dates = &value["date-parts"];
                if !dates[1].is_null() || !dates[0][1].is_null() {
                    parts.push(Part::Details(i, key.clone()));
                }
            }
        }
        for (i, cites) in self.citations.iter().enumerate() {
            for (n, cite) in cites.iter().enumerate() {
                let keys = cite.as_object().into_iter().flat_map(Map::keys);
                let keys = keys.filter(|key| *key != "id");
                parts.extend(keys.map(|key| Part::CiteField(i, n, key.clone())));
            }
        }
        parts
    }

    /// The document without some parts, and where the place is now. There is
    /// none if the place itself would be gone.
    fn without(&self, place: Place, parts: &[Part]) -> Option<(Document, Place)> {
        let mut document = self.clone();
        for part in parts {
            match part {
                Part::Field(i, key) => {
                    document.items[*i].as_object_mut()?.retain(|k, _| k != key);
                }
                Part::Details(i, key) => {
                    if let Some(date) = document.items[*i].get_mut(key) {
                        let year = date["date-parts"][0][0].clone();
                        *date = json!({ "date-parts": [[year]] });
                    }
                }
                Part::Element(i, key, n) => {
                    if let Some(list) = document.items[*i].get_mut(key) {
                        list[*n] = Value::Null;
                    }
                }
                Part::CiteField(i, n, key) => {
                    let cite = document.citations[*i][*n].as_object_mut()?;
                    cite.retain(|k, _| k != key);
                }
                Part::Notes => document.notes = None,
                Part::Citation(_) | Part::Item(_) => {}
            }
        }
        // Elements only leave now, because the parts count the old ones.
        for item in &mut document.items {
            for (_, value) in item.as_object_mut()? {
                if let Value::Array(list) = value {
                    list.retain(|element| !element.is_null());
                }
            }
            item.as_object_mut()?
                .retain(|_, value| value.as_array().is_none_or(|list| !list.is_empty()));
        }
        let is_gone = |id: &Value| {
            let mut gone = parts.iter().filter_map(|part| match part {
                Part::Item(i) => Some(&self.items[*i]["id"]),
                _ => None,
            });
            gone.any(|other| other == id)
        };
        document.items.retain(|item| !is_gone(&item["id"]));
        let mut new_place = (place == Place::Bibliography).then_some(place);
        let mut citations = Vec::new();
        let mut notes = Vec::new();
        for (i, mut cites) in document.citations.into_iter().enumerate() {
            cites.retain(|cite| !is_gone(&cite["id"]));
            if cites.is_empty() || parts.contains(&Part::Citation(i)) {
                continue;
            }
            if place == Place::Citation(i) {
                new_place = Some(Place::Citation(citations.len()));
            }
            citations.push(cites);
            notes.extend(document.notes.as_ref().map(|notes| notes[i]));
        }
        document.citations = citations;
        document.notes = document.notes.map(|_| notes);
        Some((document, new_place?))
    }
}

/// So many whole documents are rendered at once. More would only take memory.
pub const BATCH: usize = 256;

/// Runs two engines. The processes stay alive, because a document is rendered
/// many times until it is small.
pub struct Engines([Vec<Process>; 2]);

impl Engines {
    pub fn new(specs: &[Spec; 2]) -> Self {
        let start = |spec: &Spec| (0..workers()).map(|_| Process::new(spec.clone())).collect();
        Engines(specs.each_ref().map(start))
    }

    pub fn ask(&mut self, jobs: &[Value]) -> Vec<(Value, Value)> {
        let timeout = Duration::from_secs(20);
        let [first, second] = &mut self.0;
        let answers = ask_with(first, jobs, timeout).into_iter();
        answers.zip(ask_with(second, jobs, timeout)).collect()
    }

    /// Leaves parts out of some cases and returns those that still show their
    /// difference, with the number of parts that are gone.
    fn attempt(&mut self, cases: &[Case], attempts: &[(usize, Vec<Part>)]) -> Vec<Attempt> {
        let without = |(i, parts): &(usize, Vec<Part>)| {
            let case = &cases[*i];
            let (document, place) = case.document.without(case.place, parts)?;
            let (kind, entries) = (case.kind.clone(), case.entries.clone());
            Some(Attempt {
                index: *i,
                parts: parts.clone(),
                case: Case {
                    document,
                    place,
                    kind,
                    entries,
                },
            })
        };
        let mut attempts: Vec<Attempt> = attempts.iter().filter_map(without).collect();
        let jobs: Vec<Value> = attempts.iter().map(|a| a.case.document.job()).collect();
        let mut answers = self.ask(&jobs).into_iter();
        attempts.retain(|Attempt { case, .. }| {
            answers.next().is_some_and(|(js, other)| {
                let found = differences(case.place, &js, &other);
                found.iter().any(|found| found.kind == case.kind)
            })
        });
        attempts
    }

    /// Takes the attempt that leaves out most, and returns which cases became
    /// smaller.
    fn take_best(
        &mut self,
        cases: &mut [Case],
        attempts: &[(usize, Vec<Part>)],
    ) -> BTreeSet<usize> {
        let mut good: BTreeMap<usize, Vec<Attempt>> = BTreeMap::new();
        for attempt in self.attempt(cases, attempts) {
            good.entry(attempt.index).or_default().push(attempt);
        }
        // What can go alone can often go together.
        let mut together = Vec::new();
        for (i, good) in &good {
            for share in [1, 2, 4] {
                let some = &good[..good.len().div_ceil(share)];
                if some.len() > 1 {
                    let parts = some.iter().flat_map(|a| a.parts.clone());
                    together.push((*i, parts.collect()));
                }
            }
        }
        for attempt in self.attempt(cases, &together) {
            good.entry(attempt.index).or_default().push(attempt);
        }
        for (i, good) in &mut good {
            if let Some(best) = good.drain(..).max_by_key(|a| a.parts.len()) {
                cases[*i] = best.case;
            }
        }
        good.into_keys().collect()
    }

    /// Makes all cases smaller until no single part can go.
    fn reduce(&mut self, cases: &mut [Case]) {
        let mut live: BTreeSet<usize> = (0..cases.len()).collect();
        let attempts: Vec<_> = live
            .iter()
            .flat_map(|&i| cases[i].guesses().into_iter().map(move |parts| (i, parts)))
            .collect();
        self.take_best(cases, &attempts);
        while !live.is_empty() {
            let mut smaller = BTreeSet::new();
            for is_large in [true, false] {
                // Halves, quarters and so on down to single parts.
                for share in (1..).map(|n| 1_usize << n) {
                    let mut attempts = Vec::new();
                    let mut is_last = true;
                    for &i in &live {
                        let Case {
                            document, place, ..
                        } = &cases[i];
                        let parts = match is_large {
                            true => document.large_parts(*place),
                            false => document.small_parts(),
                        };
                        let size = parts.len().div_ceil(share).max(1);
                        is_last &= size == 1;
                        attempts.extend(parts.chunks(size).map(|parts| (i, parts.to_vec())));
                    }
                    smaller.append(&mut self.take_best(cases, &attempts));
                    if is_last {
                        break;
                    }
                }
            }
            live = smaller;
        }
    }
}

struct Attempt {
    /// The case among all of them.
    index: usize,
    parts: Vec<Part>,
    /// The case without the parts.
    case: Case,
}

impl Case {
    /// First steps that often work: only the cites or only the entry with the
    /// difference.
    fn guesses(&self) -> Vec<Vec<Part>> {
        let mut parts = self.document.large_parts(self.place);
        let items = &self.document.items;
        match self.place {
            Place::Citation(i) => {
                let cites = &self.document.citations[i];
                parts.retain(|part| match part {
                    Part::Item(i) => cites.iter().all(|cite| cite["id"] != items[*i]["id"]),
                    _ => true,
                });
                vec![parts]
            }
            Place::Bibliography if !self.entries.is_empty() => {
                let shows = |item: &Value| self.entries.iter().any(|id| item["id"] == **id);
                parts.retain(|part| !matches!(part, Part::Item(i) if shows(&items[*i])));
                vec![parts]
            }
            Place::Bibliography if items.len() <= 20 => {
                let items = (0..items.len()).map(Part::Item);
                let only = |item: Part| {
                    let parts = parts.iter().filter(|part| **part != item);
                    parts.cloned().collect()
                };
                items.map(only).collect()
            }
            Place::Bibliography => Vec::new(),
        }
    }
}

/// How often two engines differ.
pub struct Counts {
    /// Citations that differ, and all of them.
    pub citations: (usize, usize),
    pub bibliographies: (usize, usize),
    pub kinds: usize,
}

/// A kind of difference.
pub struct Finding {
    pub kind: String,
    /// How many styles show it.
    pub styles: usize,
    /// A small document that shows it, with the text of each engine.
    pub document: Document,
    pub texts: Texts,
}

/// Compares two engines and makes a small document for each of the most common
/// kinds of differences.
pub fn compare(specs: &[Spec; 2], documents: &[Document], most: usize) -> (Counts, Vec<Finding>) {
    let mut engines = Engines::new(specs);
    let mut kinds: BTreeMap<String, (BTreeSet<&str>, Case)> = BTreeMap::new();
    let mut counts = [(0, 0); 2];
    let mut ask = |documents: &[Document]| {
        let jobs: Vec<Value> = documents.iter().map(Document::job).collect();
        engines.ask(&jobs)
    };
    let answers = documents.chunks(BATCH).flat_map(&mut ask);
    for (document, (js, other)) in documents.iter().zip(answers) {
        let citations = (0..document.citations.len()).map(Place::Citation);
        for place in citations.chain([Place::Bibliography]) {
            let found = differences(place, &js, &other);
            let count = &mut counts[usize::from(place == Place::Bibliography)];
            count.1 += 1;
            count.0 += usize::from(!found.is_empty());
            for Difference { kind, entries, .. } in found {
                let case = || Case {
                    document: document.clone(),
                    place,
                    kind: kind.clone(),
                    entries,
                };
                let entry = kinds.entry(kind.clone());
                let (styles, _) = entry.or_insert_with(|| (BTreeSet::new(), case()));
                styles.insert(&document.style);
            }
        }
    }
    let [citations, bibliographies] = counts;
    let counts = Counts {
        citations,
        bibliographies,
        kinds: kinds.len(),
    };
    let mut kinds: Vec<(usize, Case)> = kinds
        .into_values()
        .map(|(styles, case)| (styles.len(), case))
        .collect();
    kinds.sort_by_key(|(styles, _)| std::cmp::Reverse(*styles));
    kinds.truncate(most);
    let (styles, mut cases): (Vec<usize>, Vec<Case>) = kinds.into_iter().unzip();
    engines.reduce(&mut cases);

    let jobs: Vec<Value> = cases.iter().map(|case| case.document.job()).collect();
    let answers = engines.ask(&jobs);
    let finding = |((case, styles), (first, second)): ((Case, usize), &(Value, Value))| {
        let mut found = differences(case.place, first, second).into_iter();
        let same = found.find(|found| found.kind == case.kind);
        Finding {
            kind: case.kind,
            styles,
            document: case.document,
            texts: same.map(|found| found.texts).unwrap_or_default(),
        }
    };
    let cases = cases.into_iter().zip(styles).zip(&answers);
    (counts, cases.map(finding).collect())
}

/// Compares an engine with citeproc-js and prints what `compare` finds.
pub fn report(paths: &Paths, engine: &str, documents: &[Document], most: usize) -> Result<()> {
    let specs = [
        Spec::find("citeproc-js", paths)?,
        Spec::find(engine, paths)?,
    ];
    let (counts, findings) = compare(&specs, documents, most);
    println!(
        "{} of {} citations and {} of {} bibliographies differ, in {} kinds",
        counts.citations.0,
        counts.citations.1,
        counts.bibliographies.0,
        counts.bibliographies.1,
        counts.kinds
    );
    let mut all = Vec::new();
    for finding in findings {
        let (js, other) = finding.texts;
        let document = finding.document.to_json();
        let count = match documents.len() {
            1 => String::new(),
            _ => format!(" in {} styles", finding.styles),
        };
        println!(
            "\n--- {}{count}\nciteproc-js: {js}\n{:13}{other}\n{document}",
            finding.kind,
            format!("{engine}:")
        );
        all.push(json!({
            "kind": finding.kind,
            "styles": finding.styles,
            "citeproc-js": js,
            "actual": other,
            "document": document,
        }));
    }
    save(paths, "reduce", engine, &Value::Array(all))
}

/// Reduces the differences in the documents of some files.
pub fn run(paths: &Paths, engine: &str, files: &[&str]) -> Result<()> {
    let read = |file: &&str| {
        let document = Document::read(paths, Path::new(file));
        document.map_err(|e| format!("{file}: {e}"))
    };
    let documents = files.iter().map(read).collect::<Result<Vec<_>>>()?;
    report(paths, engine, &documents, usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> Document {
        let value = json!({
            "items": [
                { "id": "a", "type": "book", "title": "A", "author": [{ "family": "Doe" }, { "family": "Roe" }] },
                { "id": "b", "type": "book", "issued": { "date-parts": [[2001, 5], [2002, 6]] } },
            ],
            "citations": [[{ "id": "b" }], [{ "id": "a", "locator": "5" }, { "id": "b" }]],
        });
        let list = |key: &str| value[key].as_array().cloned().unwrap();
        Document {
            style: "apa".to_owned(),
            xml: String::new(),
            lang: None,
            items: list("items"),
            citations: list("citations")
                .iter()
                .map(|cites| cites.as_array().cloned().unwrap())
                .collect(),
            notes: Some(vec![1, 3]),
        }
    }

    #[test]
    fn leaves_parts_out() {
        let place = Place::Citation(1);
        let parts = [
            Part::Citation(0),
            Part::Element(0, "author".to_owned(), 0),
            Part::Details(1, "issued".to_owned()),
            Part::CiteField(1, 0, "locator".to_owned()),
        ];
        let (small, place) = document().without(place, &parts).unwrap();
        assert_eq!(place, Place::Citation(0));
        assert_eq!(
            small.to_json(),
            json!({
                "style": "apa",
                "items": [
                    { "id": "a", "type": "book", "title": "A", "author": [{ "family": "Roe" }] },
                    { "id": "b", "type": "book", "issued": { "date-parts": [[2001]] } },
                ],
                "citations": [[{ "id": "a" }, { "id": "b" }]],
                "notes": [3],
            })
        );
        let (small, _) = small.without(place, &[Part::Notes]).unwrap();
        assert_eq!(small.notes, None);
    }

    #[test]
    fn keeps_the_place_of_the_difference() {
        let without = |place, parts: &[Part]| document().without(place, parts);
        let (small, _) = without(Place::Citation(1), &[Part::Item(1)]).unwrap();
        assert_eq!(small.citations.len(), 1);
        assert!(without(Place::Citation(0), &[Part::Item(1)]).is_none());
        assert!(without(Place::Bibliography, &[Part::Item(1)]).is_some());
        let parts = document().large_parts(Place::Citation(1));
        assert_eq!(parts, [Part::Citation(0), Part::Item(0), Part::Item(1)]);
    }
}
