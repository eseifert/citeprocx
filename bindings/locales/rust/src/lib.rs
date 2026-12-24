#![doc = include_str!("../README.md")]

use std::sync::OnceLock;

use citeprocx::{Limits, Locale, Style};

static FILES: &[(&str, &[u8])] = include!("../data/files.rs");
static PARSED: [OnceLock<Locale>; FILES.len()] = [const { OnceLock::new() }; FILES.len()];

/// The languages for which there is a file, such as `en-US`.
pub fn available() -> impl Iterator<Item = &'static str> {
    FILES.iter().map(|(lang, _)| *lang)
}

/// The XML for one of the available languages.
pub fn read(lang: &str) -> Option<&'static [u8]> {
    FILES.iter().find(|file| file.0 == lang).map(|file| file.1)
}

/// The locales that a document with this style needs, the most important one
/// first. `lang` is the language of the document, by default that of the style.
///
/// Every file is parsed when it is needed for the first time, and then kept.
pub fn for_style(style: &Style, lang: Option<&str>) -> Vec<&'static Locale> {
    let locales = style.locales(lang);
    locales.iter().filter_map(|lang| parsed(lang)).collect()
}

fn parsed(lang: &str) -> Option<&'static Locale> {
    let index = FILES.iter().position(|file| file.0 == lang)?;
    Some(PARSED[index].get_or_init(|| {
        // The files are part of this crate, and the tests parse all of them.
        Locale::parse(FILES[index].1, &Limits::default()).expect("a valid locale file")
    }))
}
