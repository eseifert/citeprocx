#![no_main]

use std::sync::OnceLock;

use citeprocx::{Citation, Cite, Document, Limits, Locale, OutputFormat, Reference, StyleFile};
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
    let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).take(20).collect();
    let cites = ids.iter().map(|id| Cite {
        locator: id.clone(),
        prefix: id.clone(),
        suffix: id.clone(),
        ..Cite::new(id)
    });
    let citation = Citation { cites: cites.collect(), note: 1 };
    let mut document =
        Document::new(&style, Some("de"), &[locale], OutputFormat::Html, limits.clone());
    document.add_references(references);
    document.push_citation(citation.clone()).expect("known references");
    // Too much work is an error, and then there is nothing to check.
    if document.update().is_ok() {
        document.bibliography().for_each(|entry| check_html(entry.text));
        check_html(document.citation(0).expect("a text"));
        if let Ok(html) = document.render_citation(&citation) {
            check_html(&html);
        }
    }
});
