//! Adapter for citeprocx.

use std::collections::HashMap;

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
            Work::Append(_) => return Err("unsupported: incremental editing".to_owned()),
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
            for entry in document.bibliography() {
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
        let texts = (0..citations.len()).map(|i| document.citation(i).unwrap_or_default());
        out.citations = texts.map(|text| or_nothing(text).to_owned()).collect();
        Ok(())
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
