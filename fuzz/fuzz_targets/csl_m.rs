#![no_main]

use std::sync::OnceLock;

use citeprocx::{
    Abbreviations, Authors, Citation, Cite, Document, Limits, Locale, Multilingual, OutputFormat,
    Reference, Style, StyleFile, Version, Versions,
};
use citeprocx_fuzz::{check_html, texts};
use libfuzzer_sys::fuzz_target;

/// Makes the settings for languages from the bits of a few bytes.
fn multilingual(bytes: &[u8]) -> Multilingual {
    let mut bytes = bytes.iter().copied().chain(std::iter::repeat(0));
    let mut versions = || {
        let bits = bytes.next().unwrap_or_default();
        let affixes = |bit: u8| (bits & bit != 0).then(|| ["[".to_owned(), "]".to_owned()]);
        Versions {
            main: match bits % 4 {
                0 | 1 => Version::Original,
                2 => Version::Transliteration,
                _ => Version::Translation,
            },
            original: affixes(4),
            transliteration: affixes(8),
            translation: affixes(16),
        }
    };
    let tags = |tags: &[&str]| tags.iter().map(|&tag| tag.to_owned()).collect();
    Multilingual {
        persons: versions(),
        institutions: versions(),
        titles: versions(),
        journals: versions(),
        publishers: versions(),
        places: versions(),
        transliterations: tags(&["ja-alalc97", "ru"]),
        translations: tags(&["en", "de"]),
        sorting: tags(&["en"]),
    }
}

/// Divides the input behind the first `end`.
fn split<'d>(data: &'d [u8], end: &[u8]) -> Option<(&'d [u8], &'d [u8])> {
    let at = data.windows(end.len()).position(|w| w == end)?;
    Some(data.split_at(at + end.len()))
}

// The input is a style, a module, lists of short forms in JSON and, on a new
// line, references in JSON. The bytes behind them choose languages.
fuzz_target!(|data: &[u8]| {
    static LOCALE: OnceLock<Locale> = OnceLock::new();
    let limits = Limits::default();
    let locale = LOCALE.get_or_init(|| {
        Locale::parse(include_bytes!("../seeds/locale/de.xml"), &Limits::default()).unwrap()
    });
    let parts = split(data, b"</style>").and_then(|(style, rest)| {
        let (module, rest) = split(rest, b"</style>")?;
        let (lists, rest) = split(rest, b"\n")?;
        Some((style, module, lists, rest))
    });
    let Some((style, module, lists, rest)) = parts else {
        return;
    };
    let end = rest
        .iter()
        .rposition(|&byte| byte == b']')
        .map_or(rest.len(), |at| at + 1);
    let (json, languages) = rest.split_at(end);
    let Ok(StyleFile::Independent(plain)) = StyleFile::parse(style, &limits) else {
        return;
    };
    let Ok(references) = Reference::parse_all(json, &limits) else {
        return;
    };
    let mut full = plain.clone();
    for name in full.modules(Some("de"), &references).iter().take(3) {
        assert!(
            !name.contains(['/', '\\']) && !name.starts_with('.'),
            "{name}"
        );
        // A bad module must leave the style as it was.
        _ = full.add_module(name, module, &limits);
    }

    let apply = |document: &mut Document| {
        if let Ok(lists) = Abbreviations::parse(lists, &limits) {
            document.set_abbreviations(lists);
        }
        document.set_multilingual(multilingual(languages));
    };
    let ids: Vec<String> = references
        .iter()
        .map(|r| r.id().to_owned())
        .take(20)
        .collect();
    let new = |style| -> Document {
        let format = OutputFormat::Html;
        let mut document = Document::new(style, Some("de"), &[locale], format, limits.clone());
        document.add_references(Reference::parse_all(json, &limits).expect("parsed before"));
        // One cite for each reference, then all of them together.
        let cite = |id: &String| Cite {
            locator: id.clone(),
            ..Cite::new(id)
        };
        let single = ids.iter().map(|id| vec![Cite::new(id)]);
        let authors = [Authors::Hidden, Authors::Shown, Authors::Only]
            .into_iter()
            .cycle();
        let mixed = ids.iter().zip(authors).map(|(id, authors)| Cite {
            authors,
            ..cite(id)
        });
        let all = [ids.iter().map(cite).collect(), mixed.collect()];
        for (cites, note) in single.chain(all).zip(1..) {
            document
                .push_citation(Citation { cites, note })
                .expect("known references");
        }
        document
    };
    let full: &Style = &full;
    let mut fresh = new(full);
    apply(&mut fresh);
    let is_ok = fresh.update().is_ok();
    if is_ok {
        let citations = (0..fresh.citation_count()).filter_map(|i| fresh.citation(i));
        citations.for_each(check_html);
        fresh
            .bibliography()
            .for_each(|entry| check_html(entry.text));
    }
    // An open document that gets the same settings later looks the same.
    let mut changed = new(&plain);
    _ = changed.update();
    changed.set_style(full, Some("de"), &[locale]);
    apply(&mut changed);
    assert_eq!(changed.update().is_ok(), is_ok);
    if is_ok {
        assert_eq!(texts(&changed), texts(&fresh));
    }
});
