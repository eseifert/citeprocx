//! Adapter for citeprocx.

use std::collections::HashMap;
use std::time::Instant;

use citeprocx::{Cite, Document, Limits, Locale, OutputFormat, Reference, StyleFile};
use conformance_adapter::{
    Citation, Engine, Job, Output, Value, Work, final_document, read_locales, serve, text,
};

/// What citeproc-js writes if a style renders nothing for a reference. The
/// test suite expects it, while citeprocx leaves the choice to the caller.
const NOTHING: &str = "[CSL STYLE ERROR: reference with no printed form.]";

struct Citeprocx {
    locales: HashMap<String, Locale>,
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

fn or_nothing(text: &str) -> &str {
    if text.is_empty() { NOTHING } else { text }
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
        let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).collect();
        let mut document = Document::new(&style, None, &files, OutputFormat::Html, limits);
        document.add_references(references);

        let mut out = Output::default();
        let error = |e: citeprocx::Error| e.to_string();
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
                for one in citations {
                    let new = citation(one);
                    let start = Instant::now();
                    document.push_citation(new).map_err(error)?;
                    document.update().map_err(error)?;
                    out.append_us.push(start.elapsed().as_secs_f64() * 1e6);
                }
                out.citations = shown(&document);
                true
            }
            Work::Steps(steps, bibliography) => {
                self.whole(&mut document, &final_document(steps), &mut out)?;
                *bibliography
            }
            Work::Document(citations) => {
                self.whole(&mut document, citations, &mut out)?;
                true
            }
        };
        if bibliography && style.has_bibliography() {
            let mut entries = String::from("<div class=\"csl-bib-body\">\n");
            // citeproc-js only marks empty entries if the numbers would show
            // that something is missing. citeprocx leaves this to the caller.
            let (_, section) = job.style.split_once("<bibliography").unwrap_or_default();
            let is_numeric = section.contains("citation-number");
            for entry in document.bibliography() {
                if entry.text.is_empty() && !is_numeric {
                    continue;
                }
                let text = or_nothing(entry.text);
                entries += &format!("  <div class=\"csl-entry\">{text}</div>\n");
            }
            out.bibliography = Some(entries + "</div>");
        }
        Ok(out)
    }
}

impl Citeprocx {
    /// Renders all citations of a document with one update.
    fn whole(
        &self,
        document: &mut Document,
        citations: &[Citation],
        out: &mut Output,
    ) -> Result<(), String> {
        for one in citations {
            let pushed = document.push_citation(citation(one));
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
