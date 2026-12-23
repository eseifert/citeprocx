//! Adapter for citeprocx.

use std::collections::HashMap;

use citeprocx::{Cite, Limits, Locale, OutputFormat, Processor, Reference, StyleFile};
use conformance_adapter::{
    Citation, Engine, Job, Output, Value, Work, final_document, read_locales, serve, text,
};

/// What citeproc-js writes if a style renders nothing for a reference. The
/// test suite expects it, while citeprocx leaves the choice to the caller.
const NOTHING: &str = "[CSL STYLE ERROR: reference with no printed form.]";

struct Citeprocx {
    locales: HashMap<String, Locale>,
}

/// The parts of a cite in memory of their own.
struct Parts {
    reference: usize,
    locator: String,
    label: String,
    prefix: String,
    suffix: String,
}

impl Parts {
    fn read(value: &Value, index: &HashMap<&str, usize>) -> Result<Self, String> {
        let get = |key: &str| text(&value[key]).unwrap_or_default();
        let id = get("id");
        Ok(Parts {
            reference: *index.get(id.as_str()).ok_or(format!("no reference {id}"))?,
            locator: get("locator"),
            label: get("label"),
            prefix: get("prefix"),
            suffix: get("suffix"),
        })
    }
}

impl Engine for Citeprocx {
    fn render(&mut self, job: &Job) -> Result<Output, String> {
        let limits = Limits::default();
        let style = match StyleFile::parse(job.style.as_bytes(), &limits) {
            Ok(StyleFile::Independent(style)) => style,
            Ok(StyleFile::Dependent(_)) => return Err("dependent style".to_owned()),
            Err(e) => return Err(e.to_string()),
        };
        let files: Vec<&Locale> = style
            .locales(None)
            .iter()
            .filter_map(|lang| self.locales.get(lang))
            .collect();
        let json = Value::Array(job.items.clone()).to_string();
        let references =
            Reference::parse_all(json.as_bytes(), &limits).map_err(|e| e.to_string())?;
        let index: HashMap<&str, usize> = references
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id(), i))
            .collect();
        let single = |cites: &Vec<Value>| Citation {
            id: String::new(),
            note: 0,
            items: cites.clone(),
        };
        let (document, bibliography) = match &job.work {
            Work::Clusters(clusters, b) => (clusters.iter().map(single).collect(), *b),
            Work::Steps(steps, b) => (final_document(steps), *b),
            Work::Document(document) => (document.clone(), true),
            Work::Append(_) => return Err("unsupported: incremental editing".to_owned()),
        };

        let format = OutputFormat::Html;
        let mut processor = Processor::new(&style, None, &files, format, limits);
        let mut out = Output::default();
        for citation in &document {
            let parts = citation.items.iter().map(|item| Parts::read(item, &index));
            let parts = parts.collect::<Result<Vec<_>, _>>()?;
            let cites: Vec<Cite> = parts
                .iter()
                .map(|p| Cite {
                    locator: &p.locator,
                    label: &p.label,
                    prefix: &p.prefix,
                    suffix: &p.suffix,
                    number: Some(p.reference as u32 + 1),
                    ..Cite::new(&references[p.reference])
                })
                .collect();
            let text = processor.citation(&cites).map_err(|e| e.to_string())?;
            out.citations.push(if text.is_empty() {
                NOTHING.to_owned()
            } else {
                text
            });
        }
        if bibliography && style.has_bibliography() {
            let mut entries = String::from("<div class=\"csl-bib-body\">\n");
            for (i, reference) in references.iter().enumerate() {
                let entry = processor.bibliography_entry(reference, Some(i as u32 + 1));
                let entry = entry.map_err(|e| e.to_string())?;
                let entry = if entry.is_empty() { NOTHING } else { &entry };
                entries += &format!("  <div class=\"csl-entry\">{entry}</div>\n");
            }
            out.bibliography = Some(entries + "</div>");
        }
        Ok(out)
    }
}

fn main() {
    let limits = Limits::default();
    let locales = read_locales()
        .into_iter()
        .map(|(lang, xml)| {
            let locale = Locale::parse(xml.as_bytes(), &limits).expect("locale file");
            (lang, locale)
        })
        .collect();
    serve(Citeprocx { locales });
}
