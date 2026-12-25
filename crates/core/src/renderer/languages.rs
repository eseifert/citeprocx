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
    let mut files = style.locales(None);
    files.sort();
    assert_eq!(files, ["de-AT", "de-DE", "en-US", "fr-FR", "ru-RU"]);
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
        let (entry, _) = renderer.entry(cite, &[], &EntryNames::default()).unwrap();
        let inner = |text: &str| text.trim_matches(['(', ')', 'f', 'a', 'x']).to_lowercase();
        // An entry starts with a capital.
        assert_eq!(inner(entry.text()), inner(&citation).to_lowercase());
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

#[test]
fn a_condition_changes_the_language_of_its_branch() {
    let term = "<text term='edition'/>";
    let branch = format!(
        "<choose><if locale='de fr' match='any'>{term}<text variable='title' quotes='true'/>\
         <group><text variable='title'/>{term}</group></if></choose>{term}"
    );
    assert_eq!(cite(&branch, &["de-DE"]), "(xAuflage„a“aAuflageAuflagef)");
    let branch = branch.replace("de fr", "de-DE ru");
    assert_eq!(cite(&branch, &["en"]), "(xeditionx)");
    for (lang, expected) in [("", "(xyesx)"), ("en-GB", "(xyesx)"), ("x", "")] {
        let branch = "<choose><if locale='en'><text value='yes'/></if></choose>";
        assert_eq!(cite(branch, &[lang]), expected, "{lang}");
    }
}

#[test]
fn a_term_can_stay_in_the_language_of_the_document() {
    let terms = "<text term='edition' default-locale='true' suffix=' '/><text term='edition'/>";
    assert_eq!(cite(terms, &["de"]), "(xedition Auflagef)");
}

#[test]
fn splits_the_languages_of_a_translation() {
    let names = "<text variable='language-name' suffix=' '/>\
                 <text variable='language-name-original'/>";
    assert_eq!(cite(names, &["en<de"]), "(xen def)");
    assert_eq!(cite(names, &["de>en"]), "(xen def)");
}
