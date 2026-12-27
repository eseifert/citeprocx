#![no_main]

use std::sync::OnceLock;

use citeprocx::{
    Authors, Citation, Cite, Document, Limits, Locale, OutputFormat, Reference, StyleFile,
};
use citeprocx_fuzz::{FORMATS, check, check_html, texts};
use libfuzzer_sys::fuzz_target;

/// The content of a document, from which a fresh one can be made.
#[derive(Default)]
struct Content {
    citations: Vec<Citation>,
    uncited: Vec<String>,
}

/// Applies an edit that is described by three bytes to the document and to its
/// content. The numbers wrap around, so every byte is valid.
fn edit(document: &mut Document, content: &mut Content, ids: &[String], bytes: [u8; 3]) {
    let [kind, first, second] = bytes.map(usize::from);
    let count = content.citations.len();
    let id = &ids[second % ids.len()];
    let cite = Cite {
        locator: if second >= 128 { id.clone() } else { String::new() },
        authors: [Authors::Shown, Authors::Hidden, Authors::Shown, Authors::Only][first / 32 % 4],
        ..Cite::new(id)
    };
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
    // An edit takes less work than a new document, so only one of them could reach
    // this limit.
    let limits = Limits { average_render_steps: usize::MAX, ..Limits::default() };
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
    // Each format is tried with links and without them.
    let links = data.len() / FORMATS.len() % 2 == 1;
    let new = || {
        let mut document =
            Document::new(&style, Some("de"), &[locale], OutputFormat::Html, limits.clone());
        document.set_links(links);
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
    // One of the other formats, so that each run stays short.
    let format = FORMATS[data.len() % FORMATS.len()];
    let mut other = Document::new(&style, Some("de"), &[locale], format, limits.clone());
    other.set_links(links);
    other.add_references(Reference::parse_all(json, &limits).expect("parsed before"));
    other.push_citation(citation.clone()).expect("known references");
    if other.update().is_ok() {
        other.bibliography().for_each(|entry| check(format, entry.text));
        check(format, other.citation(0).expect("a text"));
    }
    // This must not change the document, which is compared below.
    let count = references.len();
    if let Ok(each) = document.render_each(references) {
        assert_eq!(each.len(), count);
        for rendered in each.into_iter().flatten() {
            check_html(&rendered.citation);
            check_html(&rendered.text);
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
