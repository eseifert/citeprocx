#![no_main]

use std::sync::OnceLock;

use citeprocx::{Cite, Limits, Locale, OutputFormat, Processor, Reference, StyleFile};
use libfuzzer_sys::fuzz_target;

/// Checks that the text only has the tags of the writer, that they are nested
/// properly, and that nothing from the input could be read as markup.
fn check_html(html: &str) {
    let mut open = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find(['<', '&', '>']) {
        rest = &rest[at..];
        if let Some(entity) = ["&#38;", "&#60;", "&#62;"].iter().find(|e| rest.starts_with(**e)) {
            rest = &rest[entity.len()..];
            continue;
        }
        let end = rest.find('>').expect("a tag without an end");
        let tag = &rest[..=end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix("</") {
            assert_eq!(open.pop(), name.strip_suffix('>'), "{html}");
            continue;
        }
        let name = tag.trim_matches(['<', '>']).split(' ').next().unwrap();
        let known = match name {
            "i" | "b" | "em" | "sup" | "sub" => tag.len() == name.len() + 2,
            "span" => tag.starts_with("<span style=\"") || tag == "<span class=\"nocase\">",
            "div" => tag.starts_with("<div class=\"csl-"),
            _ => false,
        };
        assert!(known, "{tag} in {html}");
        open.push(name);
    }
    assert!(open.is_empty(), "{open:?} in {html}");
}

// The input is a style, directly followed by references in JSON.
fuzz_target!(|data: &[u8]| {
    static LOCALE: OnceLock<Locale> = OnceLock::new();
    let limits = Limits::default();
    let locale = LOCALE.get_or_init(|| {
        Locale::parse(include_bytes!("../seeds/locale/de.xml"), &Limits::default()).unwrap()
    });
    let end = b"</style>";
    let Some(at) = data.windows(end.len()).position(|w| w == end) else {
        return;
    };
    let (style, json) = data.split_at(at + end.len());
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style, &limits) else {
        return;
    };
    let Ok(references) = Reference::parse_all(json, &limits) else {
        return;
    };
    let cites: Vec<Cite> = references
        .iter()
        .take(20)
        .map(|reference| Cite {
            locator: reference.id(),
            prefix: reference.id(),
            suffix: reference.id(),
            number: Some(1),
            ..Cite::new(reference)
        })
        .collect();
    for format in [OutputFormat::Html, OutputFormat::Plain] {
        let mut processor = Processor::new(&style, Some("de"), &[locale], format, limits.clone());
        let entries = cites
            .iter()
            .map(|cite| processor.bibliography_entry(cite.reference, cite.number))
            .collect::<Vec<_>>();
        let citation = processor.citation(&cites);
        if format == OutputFormat::Html {
            entries.iter().flatten().for_each(|html| check_html(html));
            citation.iter().for_each(|html| check_html(html));
        }
    }
});
