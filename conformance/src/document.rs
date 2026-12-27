//! A document as a file, in the form that `conformance/README.md` describes.

use std::path::Path;

use serde_json::{Value, json};

use crate::engine::Paths;
use crate::read_json;

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug)]
pub struct Document {
    /// See [`read_style`].
    pub style: String,
    pub xml: String,
    pub lang: Option<String>,
    /// The references in CSL JSON.
    pub items: Vec<Value>,
    /// The cites of each citation.
    pub citations: Vec<Vec<Value>>,
    /// The number of the note for each citation. Without it, each stands in a
    /// note of its own.
    pub notes: Option<Vec<u32>>,
}

impl Document {
    pub fn read(paths: &Paths, path: &Path) -> Result<Self> {
        let value = read_json(path)?;
        let list = |key: &str| value[key].as_array().cloned();
        let items = list("items").ok_or("items is missing")?;
        let citations: Vec<Vec<Value>> = match list("citations") {
            Some(citations) => citations
                .iter()
                .map(|cites| cites.as_array().cloned())
                .collect::<Option<_>>()
                .ok_or("a citation is no list of cites")?,
            None => items
                .iter()
                .map(|i| vec![json!({ "id": i["id"] })])
                .collect(),
        };
        let notes: Option<Vec<u32>> = match list("notes") {
            Some(notes) => {
                let number = |n: &Value| u32::try_from(n.as_u64()?).ok();
                let numbers: Option<Vec<u32>> = notes.iter().map(number).collect();
                let numbers = numbers.filter(|n| n.len() == citations.len());
                Some(numbers.ok_or("notes needs a number for each citation")?)
            }
            None => None,
        };
        let style = value["style"].as_str().ok_or("style is missing")?;
        Ok(Document {
            xml: read_style(paths, path, style)?,
            style: style.to_owned(),
            lang: value["lang"].as_str().map(str::to_owned),
            items,
            citations,
            notes,
        })
    }

    /// The same form that `read` takes.
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "style": self.style,
            "items": self.items,
            "citations": self.citations,
        });
        if let Some(lang) = &self.lang {
            value["lang"] = lang.as_str().into();
        }
        if let Some(notes) = &self.notes {
            value["notes"] = json!(notes);
        }
        value
    }

    pub fn job(&self) -> Value {
        let note = |i: usize| match &self.notes {
            Some(notes) => notes[i] as usize,
            None => i + 1,
        };
        let citation = |(i, cites): (usize, &Vec<Value>)| {
            json!({
                "citationID": format!("c{i}"),
                "citationItems": cites,
                "properties": { "noteIndex": note(i) },
            })
        };
        let citations: Vec<Value> = self.citations.iter().enumerate().map(citation).collect();
        json!({
            "work": "document",
            "style": self.xml,
            "lang": self.lang,
            "items": self.items,
            "citations": citations,
            "entry_ids": true,
            // Styles of CSL-M need them for laws and cases.
            "modules": self.xml.contains("mlz1\""),
        })
    }
}

/// A style from the repository, one of another downloaded directory such as
/// `csl-m-styles/jm-indigobook`, or a file next to the document.
pub fn read_style(paths: &Paths, document: &Path, name: &str) -> Result<String> {
    let path = match name.ends_with(".csl") {
        true => document.with_file_name(name),
        false if name.contains('/') => paths.upstream.join(format!("{name}.csl")),
        false => paths.upstream.join(format!("styles/{name}.csl")),
    };
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}
