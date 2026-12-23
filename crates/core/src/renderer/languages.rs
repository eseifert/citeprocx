//! Tests of the layouts that CSL-M has for single languages.

use super::*;
use crate::style::StyleFile;

const NS: &str = "xmlns='http://purl.org/net/xbiblio/csl'";

fn locale(lang: &str, edition: &str, [open, close]: [&str; 2]) -> Locale {
    let xml = format!(
        "<locale {NS} xml:lang='{lang}'><terms><term name='edition'>{edition}</term>\
         <term name='open-quote'>{open}</term><term name='close-quote'>{close}</term>\
         </terms></locale>"
    );
    Locale::parse(xml.as_bytes(), &Limits::default()).unwrap()
}

/// Cites references in these languages with the same content in every layout.
fn cite(content: &str, languages: &[&str]) -> String {
    let layout = |lang: &str, name: &str| {
        format!(
            "<layout {lang} prefix='({name}' delimiter='|{name}|' suffix='{name})'>\
             {content}</layout>"
        )
    };
    let layouts = [
        layout("locale='fr de'", "f"),
        layout("locale='de-AT ru'", "a"),
        layout("", "x"),
    ];
    let style = format!(
        "<style {NS} class='in-text' version='1.1mlz1'><info><title>T</title><id>i</id></info>\
         <citation>{0}</citation><bibliography>{0}</bibliography></style>",
        layouts.concat()
    );
    let limits = Limits::default();
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let files = style.locales(None);
    assert_eq!(files, ["en-US", "fr-FR", "de-DE", "de-AT", "ru-RU"]);
    let items = languages
        .iter()
        .map(|lang| format!(r#"{{"id": "{lang}", "title": "a", "language": "{lang}"}}"#));
    let json = format!("[{}]", items.collect::<Vec<_>>().join(","));
    let references = Reference::parse_all(json.as_bytes(), &limits).unwrap();
    let cites: Vec<Cite> = references.iter().map(Cite::new).collect();
    let locales = [
        locale("en-US", "edition", ["“", "”"]),
        locale("de-DE", "Auflage", ["„", "“"]),
        locale("fr-FR", "édition", ["«", "»"]),
    ];
    let locales: Vec<&Locale> = locales.iter().collect();
    let format = OutputFormat::Plain;
    let mut renderer = Renderer::new(&style, &Lang::default(), &locales, format, limits);
    let citation = renderer.citation(&cites).unwrap();
    if let [cite] = &cites[..] {
        let (entry, _) = renderer.entry(cite, &EntryNames::default()).unwrap();
        let inner = |text: &str| text.trim_matches(['(', ')', 'f', 'a', 'x']).to_lowercase();
        // An entry starts with a capital.
        assert_eq!(inner(&entry), inner(&citation).to_lowercase());
    }
    citation
}

#[test]
fn chooses_the_layout_for_the_language() {
    let term = "<text term='edition'/>";
    for (lang, expected) in [
        ("fr-CA", "(xéditionf)"),
        ("de", "(xAuflagef)"),
        ("de-AT", "(xAuflagef)"),
        ("de>en", "(xAuflagef)"),
        ("en<de", "(xAuflagef)"),
        // Without a locale file the terms are English.
        ("ru", "(xeditiona)"),
        ("en", "(xeditionx)"),
        ("German", "(xeditionx)"),
        ("", "(xeditionx)"),
    ] {
        assert_eq!(cite(term, &[lang]), expected, "{lang}");
    }
}

#[test]
fn every_cite_keeps_its_language() {
    let title = "<text variable='title' quotes='true'/>";
    assert_eq!(cite(title, &["en", "fr", "de"]), "(x“a”|x|«a»|f|„a“f)");
}
