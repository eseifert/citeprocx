//! Adapter for weavon-citeproc.

use std::collections::{BTreeMap, HashMap};

use conformance_adapter::{Citation, Engine, Job, Output, Value, Work, final_document, serve, text};
use weavon_ast::Inline;
use weavon_citeproc::citeproc::{self as cp, CitationItem, Input};
use weavon_citeproc::locale::{effective_language, get_locale};
use weavon_citeproc::markup::Markup;
use weavon_citeproc::output::{RenderOptions, markup_to_inlines, parse_csl_json};
use weavon_citeproc::reference::{Reference, Val};
use weavon_citeproc::{Locale, merge_locales, parse_locale, parse_style};
use weavon_core::Context;

/// Low enough for the stack of the main thread, far above any real input.
const DEPTH: usize = 200;

struct Weavon {
    locales: HashMap<String, String>,
}

impl Engine for Weavon {
    fn render(&mut self, job: &Job) -> Result<Output, String> {
        let mut context = Context::pure();
        context.limits.max_nesting_depth = DEPTH;
        let style = parse_style(&mut context, &job.style).map_err(|e| e.to_string())?;

        let language = effective_language(None, &style);
        let mut lookup = |code: &str| {
            Ok::<_, String>(self.locales.get(code).map(|xml| parse_locale(xml, DEPTH)))
        };
        let english = lookup("en-US")?.ok_or("no en-US locale")?.map_err(|e| e.to_string())?;
        let base = match get_locale(&language, &mut lookup)? {
            Some(found) => found.map_err(|e| e.to_string())?.merge(&english),
            None => english,
        };
        let locale = merge_locales(&style, &language, &base);

        let json = Value::Array(job.items.clone()).to_string();
        let references = weavon_citeproc::csljson::read_references(&json, DEPTH)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|r| to_inlines(r, &locale))
            .collect::<Result<Vec<_>, String>>()?;

        let (document, bibliography, standalone) = match &job.work {
            Work::Clusters(clusters, b) => (
                clusters
                    .iter()
                    .map(|c| Citation { id: String::new(), note: 0, items: c.clone() })
                    .collect(),
                *b,
                true,
            ),
            Work::Steps(steps, b) => (final_document(steps), *b, false),
            Work::Document(d) => (d.clone(), true, false),
            Work::Append(_) => return Err("unsupported: incremental editing".into()),
        };
        let citations = document
            .iter()
            .map(|c| {
                Ok(cp::Citation {
                    reset_position: standalone,
                    note_number: (c.note > 0).then_some(i64::from(c.note)),
                    items: c.items.iter().map(|i| cite(i, &locale)).collect::<Result<_, _>>()?,
                    ..Default::default()
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        let result = cp::citeproc(
            RenderOptions::default(),
            Input {
                style: &style,
                locale: &locale,
                lang: Some(&language),
                abbreviations: None,
                references,
                citations: &citations,
                max_depth: DEPTH,
            },
        )
        .map_err(|e| format!("{e:?}"))?;

        let mut out = Output {
            citations: result.citations.iter().map(|c| html(c)).collect(),
            ..Default::default()
        };
        if bibliography && style.bibliography.is_some() {
            let mut bib = String::from("<div class=\"csl-bib-body\">");
            for (_, entry) in &result.bibliography {
                bib.push_str("<div class=\"csl-entry\">");
                bib.push_str(&html(entry));
                bib.push_str("</div>");
            }
            bib.push_str("</div>");
            out.bibliography = Some(bib);
        }
        Ok(out)
    }
}

fn cite(value: &Value, locale: &Locale) -> Result<CitationItem, String> {
    let affix = |key: &str| {
        value[key]
            .as_str()
            .map(|s| parse_csl_json(locale, s, DEPTH).map_err(|e| format!("{e:?}")))
            .transpose()
    };
    Ok(CitationItem {
        label: value["label"].as_str().map(str::to_owned),
        locator: text(&value["locator"]),
        prefix: affix("prefix")?,
        suffix: affix("suffix")?,
        ..CitationItem::new(&text(&value["id"]).unwrap_or_default())
    })
}

fn to_inlines(
    r: Reference<Vec<Markup>>,
    locale: &Locale,
) -> Result<Reference<Vec<Inline>>, String> {
    let mut variables = BTreeMap::new();
    for (key, value) in r.variables {
        let value = match value {
            Val::Fancy(m) => {
                Val::Fancy(markup_to_inlines(locale, &m, DEPTH).map_err(|e| format!("{e:?}"))?)
            }
            Val::Text(t) => Val::Text(t),
            Val::Num(n) => Val::Num(n),
            Val::Names(n) => Val::Names(n),
            Val::Date(d) => Val::Date(d),
        };
        variables.insert(key, value);
    }
    Ok(Reference { id: r.id, kind: r.kind, variables })
}

/// The formatting around a piece of text.
#[derive(Clone, Copy, Default)]
struct Around {
    italic: bool,
    bold: bool,
    small_caps: bool,
}

fn html(inlines: &[Inline]) -> String {
    let mut out = String::new();
    write_all(inlines, Around::default(), &mut out);
    out
}

fn write_all(inlines: &[Inline], around: Around, out: &mut String) {
    inlines.iter().for_each(|i| write(i, around, out));
}

/// Writes the HTML dialect of the test suite. Emphasis inside emphasis turns
/// upright: Weavon leaves that to the writer.
fn write(inline: &Inline, around: Around, out: &mut String) {
    let mut wrap = |open: &str, inner: &[Inline], close: &str, around: Around| {
        out.push_str(open);
        write_all(inner, around, out);
        out.push_str(close);
    };
    const END: &str = "</span>";
    match inline {
        Inline::Emph(i) if around.italic => {
            let around = Around { italic: false, ..around };
            wrap("<span style=\"font-style:normal;\">", i, END, around);
        }
        Inline::Emph(i) => wrap("<i>", i, "</i>", Around { italic: true, ..around }),
        Inline::Strong(i) if around.bold => {
            let around = Around { bold: false, ..around };
            wrap("<span style=\"font-weight:normal;\">", i, END, around);
        }
        Inline::Strong(i) => wrap("<b>", i, "</b>", Around { bold: true, ..around }),
        Inline::SmallCaps(i) if around.small_caps => {
            let around = Around { small_caps: false, ..around };
            wrap("<span style=\"font-variant:normal;\">", i, END, around);
        }
        Inline::SmallCaps(i) => {
            let around = Around { small_caps: true, ..around };
            wrap("<span style=\"font-variant:small-caps;\">", i, END, around);
        }
        Inline::Underline(i) => {
            wrap("<span style=\"text-decoration:underline;\">", i, END, around);
        }
        Inline::Superscript(i) => wrap("<sup>", i, "</sup>", around),
        Inline::Subscript(i) => wrap("<sub>", i, "</sub>", around),
        Inline::Strikeout(i) | Inline::Quoted(_, i) => wrap("", i, "", around),
        Inline::Cite(b) => wrap("", &b.1, "", around),
        Inline::Link(b) | Inline::Image(b) => wrap("", &b.1, "", around),
        Inline::Span(b) => {
            let class = b.0.classes.first().map_or("", |c| c.as_str());
            match class {
                "csl-block" | "csl-left-margin" | "csl-right-inline" | "csl-indent" => {
                    wrap(&format!("<div class=\"{class}\">"), &b.1, "</div>", around);
                }
                "nodecor" => {
                    let style = if around.small_caps { "font-variant" } else { "font-style" };
                    let open = format!("<span style=\"{style}:normal;\">");
                    wrap(&open, &b.1, END, Around::default());
                }
                _ => wrap("", &b.1, "", around),
            }
        }
        Inline::Str(s) => escape(s, out),
        Inline::Code(b) => escape(&b.1, out),
        Inline::Math(_, s) => escape(s, out),
        Inline::RawInline(b) => escape(&b.1, out),
        Inline::Space => out.push(' '),
        Inline::SoftBreak | Inline::LineBreak => out.push('\n'),
        Inline::Note(_) => {}
    }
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
    serve(Weavon { locales: conformance_adapter::read_locales() });
}
