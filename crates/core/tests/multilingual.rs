//! Fields that the data has in several languages.

use citeprocx::{
    Citation, Cite, Document, Limits, Multilingual, OutputFormat, Reference, StyleFile, Version,
    Versions,
};

/// Renders one citation per reference. The setting comes from the user, the
/// `locale` and the `parts` belong to the style.
fn show(
    version: &str,
    locale: &str,
    parts: &str,
    items: &str,
    cites: &[&str],
    wanted: Option<Multilingual>,
) -> Vec<String> {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='{version}' \
         default-locale='{locale}'><info><title>T</title><id>i</id></info>{parts}</style>"
    );
    let limits = Limits::default();
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &limits) else {
        panic!("not a style: {xml}");
    };
    let references = Reference::parse_all(items.as_bytes(), &limits).unwrap();
    let mut document = Document::new(&style, None, &[], OutputFormat::Html, limits);
    document.add_references(references);
    if let Some(wanted) = wanted {
        document.set_multilingual(wanted);
    }
    for (note, cite) in (1..).zip(cites) {
        let cites = cite.split(' ').map(Cite::new).collect();
        document.push_citation(Citation { cites, note }).unwrap();
    }
    document.update().unwrap();
    let texts = (0..cites.len()).map(|i| document.citation(i).unwrap().to_owned());
    texts.collect()
}

fn around(before: &str, behind: &str) -> Option<[String; 2]> {
    Some([before.to_owned(), behind.to_owned()])
}

/// Transliterations with the original and a translation behind them.
fn all_versions() -> Versions {
    Versions {
        main: Version::Transliteration,
        original: around(" (", ")"),
        translation: around(" [", "]"),
        ..Versions::default()
    }
}

fn wanted() -> Multilingual {
    Multilingual {
        titles: all_versions(),
        journals: all_versions(),
        ..Multilingual::default()
    }
}

const LOCALE: &str = "en-US-x-translit-ja-alalc97";

const TITLES: &str = r#"[{"id": 1, "title": "民法", "container-title": "雑誌", "title-short": "民",
    "language": "ja", "multi": {"_keys": {
        "title": {"ja-alalc97": "minpō no hanashi", "en": "a civil code"},
        "container-title": {"JA": "Zasshi"}}}}]"#;

fn title(attributes: &str, wanted: Option<Multilingual>) -> String {
    let layout =
        format!("<citation><layout><text variable='title' {attributes}/></layout></citation>");
    show("1.0", LOCALE, &layout, TITLES, &["1"], wanted).remove(0)
}

#[test]
fn shows_the_original_by_default() {
    assert_eq!(title("", None), "民法");
    assert_eq!(title("", Some(Multilingual::default())), "民法");
}

#[test]
fn shows_several_versions() {
    let show = |attributes| title(attributes, Some(wanted()));
    assert_eq!(show(""), "minpō no hanashi (民法) [a civil code]");
    // Only the main version has the affixes and italics.
    assert_eq!(
        show("font-style='italic' prefix='(' suffix=')'"),
        "(<i>minpō no hanashi</i>) (民法) [a civil code]"
    );
    assert_eq!(
        show("suffix='.'"),
        "minpō no hanashi (民法) [a civil code]."
    );
    // Every version follows the rules of its own language.
    assert_eq!(
        show("text-case='title'"),
        "minpō no hanashi (民法) [A Civil Code]"
    );
    // The short form is not transliterated, so the whole title takes its place.
    assert_eq!(show("form='short'"), "minpō no hanashi (民) [a civil code]");
}

#[test]
fn additional_versions_stay_upright() {
    let layout = "<citation><layout><group font-style='italic'><text variable='title'/></group></layout></citation>";
    let texts = show("1.0", LOCALE, layout, TITLES, &["1"], Some(wanted()));
    assert_eq!(
        texts[0],
        "<i>minpō no hanashi<span style=\"font-style:normal;\"> (民法)</span>\
         <span style=\"font-style:normal;\"> [a civil code]</span></i>"
    );
}

#[test]
fn leaves_out_what_is_missing_or_the_same() {
    let layout = "<citation><layout><text variable='container-title'/></layout></citation>";
    let show = |wanted| show("1.0", LOCALE, layout, TITLES, &["1"], Some(wanted)).remove(0);
    // "ja" is good enough for "ja-alalc97".
    assert_eq!(show(wanted()), "Zasshi (雑誌)");
    let translated = Multilingual {
        journals: Versions {
            main: Version::Translation,
            ..all_versions()
        },
        ..Multilingual::default()
    };
    assert_eq!(show(translated), "雑誌");
}

#[test]
fn the_language_of_a_field_decides_about_its_case() {
    let layout = "<citation><layout><text variable='title' text-case='title'/></layout></citation>";
    let items = r#"[{"id": 1, "title": "minpō no hanashi", "multi": {"main": {"title": "ja"}}},
        {"id": 2, "title": "a civil code"}]"#;
    let texts = show("1.0", "en-US", layout, items, &["1", "2"], None);
    assert_eq!(texts, ["minpō no hanashi", "A Civil Code"]);
}

#[test]
fn repeated_cites_have_one_version() {
    let ibid = "<choose><if position='ibid'><text value='ibid '/></if></choose>";
    let layout =
        |ibid| format!("<citation><layout>{ibid}<text variable='title'/></layout></citation>");
    let show = |ibid| {
        let layout = layout(ibid);
        show("1.0", LOCALE, &layout, TITLES, &["1", "1"], Some(wanted()))
    };
    let whole = "minpō no hanashi (民法) [a civil code]";
    assert_eq!(show(ibid), [whole, "ibid minpō no hanashi"]);
    assert_eq!(show(""), [whole, whole]);
}

#[test]
fn sorts_by_another_version() {
    let items = r#"[
        {"id": 1, "title": "A", "multi": {"_keys": {"title": {"ja-Hrkt": "う"}}}},
        {"id": 2, "title": "B", "multi": {"_keys": {"title": {"ja-Hrkt": "あ"}}}}]"#;
    for key in ["variable='title'", "macro='m'"] {
        let parts = format!(
            "<macro name='m'><text variable='title'/></macro><citation><sort><key {key}/></sort>\
             <layout delimiter=' '><text variable='title'/></layout></citation>"
        );
        let sorted = |locale| show("1.0", locale, &parts, items, &["1 2"], None).remove(0);
        assert_eq!(sorted("en-US"), "A B");
        assert_eq!(sorted("en-US-x-sort-ja-Hrkt"), "B A");
    }
    let wanted = Multilingual {
        sorting: vec!["JA-Hrkt".to_owned()],
        ..Multilingual::default()
    };
    let parts = "<citation><sort><key variable='title'/></sort>\
                 <layout delimiter=' '><text variable='title'/></layout></citation>";
    assert_eq!(
        show("1.0", "en-US", parts, items, &["1 2"], Some(wanted)),
        ["B A"]
    );
}
