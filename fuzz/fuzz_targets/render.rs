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
            "span" => {
                tag.starts_with("<span style=\"")
                    || ["<span class=\"nocase\">", "<span class=\"baseline\">"].contains(&tag)
            }
            "div" => tag.starts_with("<div class=\"csl-"),
            _ => false,
        };
        assert!(known, "{tag} in {html}");
        open.push(name);
    }
    assert!(open.is_empty(), "{open:?} in {html}");
}

/// The content of a document, from which a fresh one can be made.
#[derive(Default)]
struct Content {
    citations: Vec<Citation>,
    uncited: Vec<String>,
}

/// All texts of a document as of the last update.
fn texts(document: &Document) -> Vec<String> {
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap_or("-"));
    let entries = document.bibliography().flat_map(|entry| [entry.id, entry.text]);
    citations.chain(entries).map(str::to_owned).collect()
}

/// Applies an edit that is described by three bytes to the document and to its
/// content. The numbers wrap around, so every byte is valid.
fn edit(document: &mut Document, content: &mut Content, ids: &[String], bytes: [u8; 3]) {
    let [kind, first, second] = bytes.map(usize::from);
    let count = content.citations.len();
    let id = &ids[second % ids.len()];
    let cite = Cite { locator: if second >= 128 { id.clone() } else { String::new() }, ..Cite::new(id) };
    match kind % 7 {
        0 => {
            let index = first % (count + 1);
            // Some notes have several citations, and some citations are not in a note.
            let citation = Citation { cites: vec![cite], note: (first / 16) as u32 };
            document.insert_citation(index, citation.clone()).unwrap();
            content.citations.insert(index, citation);
        }
        1 if count > 0 => {
            let citation = &mut content.citations[first % count];
            citation.cites.push(cite);
            document.replace_citation(first % count, citation.clone()).unwrap();
        }
        2 if count > 0 => {
            let removed = document.remove_citation(first % count).unwrap();
            assert_eq!(removed, content.citations.remove(first % count));
        }
        3 if count > 0 => {
            let (from, to) = (first % count, second % count);
            document.move_citation(from, to).unwrap();
            let citation = content.citations.remove(from);
            content.citations.insert(to, citation);
        }
        4 if count > 0 => {
            document.set_note(first % count, second as u32).unwrap();
            content.citations[first % count].note = second as u32;
        }
        5 => {
            content.uncited = ids.iter().skip(first % ids.len()).step_by(2).cloned().collect();
            document.set_uncited(content.uncited.iter().map(String::as_str)).unwrap();
        }
        // Too much work is an error that must not do any harm.
        _ => _ = document.update(),
    }
}

// The input is a style, directly followed by references in JSON. All bytes
// behind the JSON are edits.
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
    let (style, rest) = data.split_at(at + end.len());
    let end = rest.iter().rposition(|&byte| byte == b']').map_or(rest.len(), |at| at + 1);
    let (json, edits) = rest.split_at(end);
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
    let new = || {
        let mut document =
            Document::new(&style, Some("de"), &[locale], OutputFormat::Html, limits.clone());
        document.add_references(Reference::parse_all(json, &limits).expect("parsed before"));
        document
    };
    let mut document = new();
    document.push_citation(citation.clone()).expect("known references");
    // Too much work is an error, and then there is nothing to check.
    if document.update().is_ok() {
        document.bibliography().for_each(|entry| check_html(entry.text));
        check_html(document.citation(0).expect("a text"));
        if let Ok(html) = document.render_citation(&citation) {
            check_html(&html);
        }
    }
    if ids.is_empty() || edits.is_empty() {
        return;
    }

    let mut content = Content { citations: vec![citation], ..Content::default() };
    for bytes in edits.as_chunks().0.iter().take(20) {
        edit(&mut document, &mut content, &ids, *bytes);
    }
    let mut fresh = new();
    fresh.set_uncited(content.uncited.iter().map(String::as_str)).unwrap();
    for citation in content.citations {
        fresh.push_citation(citation).unwrap();
    }
    let results = (document.update().is_ok(), fresh.update().is_ok());
    assert_eq!(results.0, results.1);
    if results.0 {
        assert_eq!(texts(&document), texts(&fresh));
    }
});
