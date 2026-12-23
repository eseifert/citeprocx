//! Adapter for hayagriva.
//!
//! The HTML writer follows the one in hayagriva's own suite test
//! (`tests/citeproc.rs`, MIT OR Apache-2.0, Copyright Martin Haug and
//! contributors), because hayagriva's normal HTML differs from the suite's.

use std::str::FromStr;

use conformance_adapter::{Engine, Job, Output, Value, Work, final_document, serve, text};
use hayagriva::citationberg::json::Item;
use hayagriva::citationberg::taxonomy::Locator;
use hayagriva::citationberg::{
    Display, FontStyle, FontVariant, FontWeight, Locale, LocaleFile, Style, TextDecoration,
    VerticalAlign,
};
use hayagriva::{
    BibliographyDriver, BibliographyRequest, CitationItem, CitationRequest, CitePurpose, Elem,
    ElemChild, Formatted, LocatorPayload, SpecificLocator,
};

struct Hayagriva {
    locales: Vec<Locale>,
}

impl Engine for Hayagriva {
    fn render(&mut self, job: &Job) -> Result<Output, String> {
        let Style::Independent(style) = Style::from_xml(&job.style).map_err(|e| e.to_string())?
        else {
            return Err("dependent style".into());
        };
        let items: Vec<Item> = job
            .items
            .iter()
            .map(|i| serde_json::from_value(i.clone()).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        let ids: Vec<String> = items
            .iter()
            .map(|i| i.id().unwrap_or_default().into())
            .collect();

        let (clusters, bibliography): (Vec<(Vec<Value>, usize)>, bool) = match &job.work {
            Work::Clusters(c, b) => (c.iter().map(|c| (c.clone(), 1)).collect(), *b),
            Work::Steps(s, b) => (
                final_document(s)
                    .into_iter()
                    .map(|c| (c.items, c.note as usize))
                    .collect(),
                *b,
            ),
            Work::Document(c) => (
                c.iter()
                    .map(|c| (c.items.clone(), c.note as usize))
                    .collect(),
                true,
            ),
            Work::Append(_) => return Err("unsupported: incremental editing".into()),
        };

        let mut driver: BibliographyDriver<'_, Item> = BibliographyDriver::new();
        let mut cited = vec![false; items.len()];
        for (cluster, note) in &clusters {
            let mut cites = Vec::new();
            for cite in cluster {
                let id = text(&cite["id"]).unwrap_or_default();
                let at = ids
                    .iter()
                    .position(|i| *i == id)
                    .ok_or(format!("no item {id}"))?;
                cited[at] = true;
                let locator = match cite["locator"].as_str() {
                    Some(value) => {
                        let label = cite["label"].as_str().unwrap_or("page");
                        let label = Locator::from_str(label)
                            .map_err(|_| format!("unknown locator {label}"))?;
                        Some(SpecificLocator(label, LocatorPayload::Str(value)))
                    }
                    None => None,
                };
                let purpose =
                    (cite["suppress-author"] == Value::Bool(true)).then_some(CitePurpose::Author);
                cites.push(CitationItem::new(&items[at], locator, None, false, purpose));
            }
            driver.citation(CitationRequest::new(
                cites,
                &style,
                None,
                &self.locales,
                Some(*note),
            ));
        }
        // The bibliography only lists cited items, so cite the others invisibly.
        if bibliography && cited.contains(&false) {
            let hidden = items
                .iter()
                .zip(&cited)
                .filter(|(_, cited)| !**cited)
                .map(|(i, _)| CitationItem::new(i, None, None, true, None))
                .collect();
            driver.citation(CitationRequest::new(
                hidden,
                &style,
                None,
                &self.locales,
                None,
            ));
        }

        let rendered = driver.finish(BibliographyRequest::new(&style, None, &self.locales));
        let mut out = Output::default();
        for citation in rendered.citations.iter().take(clusters.len()) {
            let mut html = String::new();
            citation.citation.0.iter().for_each(|c| child(c, &mut html));
            out.citations.push(join_runs(html));
        }
        if bibliography && let Some(bib) = &rendered.bibliography {
            let mut html = String::from("<div class=\"csl-bib-body\">");
            for item in &bib.items {
                html.push_str("<div class=\"csl-entry\">");
                if let Some(first) = &item.first_field {
                    html.push_str("<div class=\"csl-left-margin\">");
                    child(first, &mut html);
                    html.push_str("</div><div class=\"csl-right-inline\">");
                }
                item.content.0.iter().for_each(|c| child(c, &mut html));
                if item.first_field.is_some() {
                    html.push_str("</div>");
                }
                html.push_str("</div>");
            }
            html.push_str("</div>");
            out.bibliography = Some(join_runs(html));
        }
        Ok(out)
    }
}

/// Joins neighbouring runs with the same formatting, which hayagriva keeps
/// apart. Readers see no difference.
fn join_runs(html: String) -> String {
    html.replace("</b><b>", "").replace("</i><i>", "")
}

fn child(c: &ElemChild, out: &mut String) {
    match c {
        ElemChild::Text(t) => formatted(t, out),
        ElemChild::Elem(e) => elem(e, out),
        ElemChild::Link { text, .. } => formatted(text, out),
        ElemChild::Markup(m) => escape(m, out),
        ElemChild::Transparent { .. } => {}
    }
}

fn elem(e: &Elem, out: &mut String) {
    let class = e.display.map(|d| match d {
        Display::Block => "csl-block",
        Display::LeftMargin => "csl-left-margin",
        Display::RightInline => "csl-right-inline",
        Display::Indent => "csl-indent",
    });
    if let Some(class) = class {
        out.push_str(&format!("<div class=\"{class}\">"));
    }
    e.children.0.iter().for_each(|c| child(c, out));
    if class.is_some() {
        out.push_str("</div>");
    }
}

fn formatted(t: &Formatted, out: &mut String) {
    let f = t.formatting;
    let start = out.len();
    let mut close = String::new();
    let mut open = |start: &str, end: &str| {
        out.push_str(start);
        close.insert_str(0, end);
    };
    match f.vertical_align {
        VerticalAlign::Sub => open("<sub>", "</sub>"),
        VerticalAlign::Sup => open("<sup>", "</sup>"),
        VerticalAlign::Baseline => open("<span style=\"baseline\">", "</span>"),
        VerticalAlign::None => {}
    }
    match f.font_weight {
        // Suite results keep plain white space out of bold text.
        FontWeight::Bold if t.text.chars().any(|c| !c.is_whitespace()) => open("<b>", "</b>"),
        FontWeight::Light => open("<span style=\"font-weight:lighter;\">", "</span>"),
        _ => {}
    }
    if f.font_style == FontStyle::Italic {
        open("<i>", "</i>");
    }
    if f.font_variant == FontVariant::SmallCaps {
        open("<span style=\"font-variant:small-caps;\">", "</span>");
    }
    if f.text_decoration == TextDecoration::Underline {
        open("<span style=\"text-decoration:underline;\">", "</span>");
    }
    // hayagriva keeps neighbouring runs with equal formatting apart. Joining
    // them makes no visible difference.
    if !close.is_empty() && out[..start].ends_with(&close) {
        let opening = out[start..].to_owned();
        let before = start - close.len();
        let run = out[..before].rfind(&opening);
        if run.is_some_and(|at| !out[at + opening.len()..before].contains(['<', '>'])) {
            out.truncate(before);
        }
    }
    escape(&t.text, out);
    out.push_str(&close);
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
}

fn main() {
    let locales = conformance_adapter::read_locales()
        .into_iter()
        .filter_map(|(tag, xml)| match LocaleFile::from_xml(&xml) {
            Ok(file) => Some(Locale::from(file)),
            Err(e) => {
                eprintln!("{tag}: {e}");
                None
            }
        })
        .collect();
    serve(Hayagriva { locales });
}
