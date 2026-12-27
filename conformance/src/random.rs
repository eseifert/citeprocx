//! Makes random documents out of the pieces in `data/random.json`, to find
//! differences that no test covers. The same seed always gives the same ones.

use serde_json::{Map, Value, json};

use crate::document::{Document, read_style};
use crate::engine::Paths;
use crate::{names_in, read_json, reduce};

/// References and citations of each document.
const LENGTH: usize = 12;
/// For so many kinds of differences a small document is made.
const KINDS: usize = 30;

/// The generator SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end.max(1) as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[self.below(list.len())]
    }

    /// Moves random elements to the front.
    fn shuffle<T>(&mut self, list: &mut [T]) {
        for i in 0..list.len() {
            let other = i + self.below(list.len() - i);
            list.swap(i, other);
        }
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn object(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flatten()
}

fn percent(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}

/// Between one and seven names, of which short lists are the most common.
fn names(random: &mut Random, data: &Value) -> Value {
    let mut names = list(&data["names"]).to_vec();
    random.shuffle(&mut names);
    names.truncate(*random.pick(&[1, 1, 1, 2, 2, 3, 4, 7]));
    names.into()
}

fn date(random: &mut Random, data: &Value) -> Value {
    if random.chance(15) {
        return random.pick(list(&data["dates"])).clone();
    }
    // Few years, so that many references have the same one.
    let year = *random.pick(&[1999, 2001, 2001, 2005, 2020]);
    let (month, day) = (1 + random.below(12), 1 + random.below(28));
    let parts = [year, month, day];
    json!({ "date-parts": [parts[..=random.below(3)]] })
}

fn item(random: &mut Random, data: &Value, index: usize, authors: &[Value]) -> Value {
    let groups = list(&data["references"]);
    let kind = random.pick(list(&groups[0]["types"])).clone();
    let mut item = Map::new();
    item.insert("id".to_owned(), format!("i{index}").into());
    item.insert("type".to_owned(), kind.clone());
    if random.chance(95) {
        item.insert(
            "title".to_owned(),
            random.pick(list(&data["titles"])).clone(),
        );
    }
    for group in groups.iter().filter(|g| list(&g["types"]).contains(&kind)) {
        for (key, share) in object(&group["names"]) {
            if random.chance(percent(share)) {
                // Authors repeat, so that there is something to tell apart.
                let names = match key == "author" {
                    true => random.pick(authors).clone(),
                    false => names(random, data),
                };
                item.insert(key.clone(), names);
            }
        }
        for (key, share) in object(&group["dates"]) {
            if random.chance(percent(share)) {
                item.insert(key.clone(), date(random, data));
            }
        }
        for (key, values) in object(&group["variables"]) {
            if let [share, values @ ..] = list(values)
                && random.chance(percent(share))
            {
                item.insert(key.clone(), random.pick(values).clone());
            }
        }
    }
    item.into()
}

fn citation(random: &mut Random, data: &Value, last: &mut usize) -> Vec<Value> {
    let mut cites: Vec<Value> = Vec::new();
    for _ in 0..*random.pick(&[1, 1, 1, 2, 2, 3]) {
        // The reference of the last cite often comes again, for "ibid.".
        if !random.chance(30) {
            *last = random.below(LENGTH);
        }
        let id = format!("i{last}");
        if cites.iter().any(|cite| cite["id"] == *id) {
            continue;
        }
        let mut cite = json!({ "id": id });
        let mut keys = Vec::new();
        if random.chance(30) {
            keys.extend(["locator", "label"]);
        }
        keys.extend(["prefix", "suffix"].iter().filter(|_| random.chance(6)));
        for key in keys {
            cite[key] = random.pick(list(&data["cites"][key])).clone();
        }
        if random.chance(4)
            && let Some(flag) = random.pick(list(&data["cites"]["flags"])).as_str()
        {
            cite[flag] = true.into();
        }
        cites.push(cite);
    }
    cites
}

/// Mostly one note for each citation. Some notes have two, and some none.
fn notes(random: &mut Random) -> Vec<u32> {
    let mut note = 1;
    let mut next = |_| {
        note += *random.pick(&[0, 1, 1, 1, 2]);
        note
    };
    (0..LENGTH).map(&mut next).collect()
}

/// A document for a style, whose language is a random one of the list.
fn document(random: &mut Random, data: &Value, languages: &[&str]) -> Document {
    let authors: Vec<Value> = (0..7).map(|_| names(random, data)).collect();
    let mut last = 0;
    Document {
        style: String::new(),
        xml: String::new(),
        lang: Some((*random.pick(languages)).to_owned()),
        items: (0..LENGTH)
            .map(|i| item(random, data, i, &authors))
            .collect(),
        citations: (0..LENGTH)
            .map(|_| citation(random, data, &mut last))
            .collect(),
        notes: None,
    }
}

/// Compares random documents with citeproc-js and makes a small document for
/// each of the most common kinds of differences.
pub fn run(
    paths: &Paths,
    engine: &str,
    csl_m: bool,
    seed: u64,
    count: usize,
    lang: Option<&str>,
) -> Result<(), String> {
    let documents = documents(paths, csl_m, seed, count, lang)?;
    reduce::report(paths, engine, &documents, KINDS)
}

/// A random document for each of `count` random styles.
pub fn documents(
    paths: &Paths,
    csl_m: bool,
    seed: u64,
    count: usize,
    lang: Option<&str>,
) -> Result<Vec<Document>, String> {
    let data = read_json(&paths.root.join("conformance/data/random.json"))?;
    let locales = names_in(&paths.upstream.join("locales"), ".xml")?;
    let languages: Vec<&str> = match lang {
        Some(lang) => vec![lang],
        None => locales
            .iter()
            .filter_map(|name| name.strip_prefix("locales-"))
            .collect(),
    };
    let directory = if csl_m { "csl-m-styles" } else { "styles" };
    let mut styles = names_in(&paths.upstream.join(directory), ".csl")?;
    let mut random = Random(seed);
    random.shuffle(&mut styles);
    styles.truncate(count);
    let mut documents = Vec::new();
    for style in styles {
        let style = match csl_m {
            true => format!("{directory}/{style}"),
            false => style,
        };
        let xml = read_style(paths, &paths.root, &style)?;
        let has_notes = xml.contains("class=\"note\"") && random.chance(50);
        documents.push(Document {
            notes: has_notes.then(|| notes(&mut random)),
            xml,
            style,
            ..document(&mut random, &data, &languages)
        });
    }
    Ok(documents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_the_same_document_for_a_seed() {
        let data = serde_json::from_str(include_str!("../data/random.json")).unwrap();
        let document = |seed| document(&mut Random(seed), &data, &["de-DE"]).to_json();
        assert_eq!(document(1), document(1));
        assert_ne!(document(1), document(2));
        for seed in 0..50 {
            let document = document(seed);
            let items = list(&document["items"]);
            assert_eq!(items.len(), LENGTH);
            for cites in list(&document["citations"]) {
                assert!(!list(cites).is_empty());
                for cite in list(cites) {
                    assert!(items.iter().any(|item| item["id"] == cite["id"]));
                }
            }
        }
    }
}
