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

#[test]
fn a_translation_can_be_in_the_language_of_the_document() {
    let layout = "<citation><layout><text variable='title'/></layout></citation>";
    let show = |main| {
        let titles = Versions {
            main,
            ..all_versions()
        };
        let wanted = Multilingual {
            titles,
            ..Multilingual::default()
        };
        show("1.0", "en-US", layout, TITLES, &["1"], Some(wanted)).remove(0)
    };
    assert_eq!(show(Version::Original), "民法 [a civil code]");
    // Without the main version, the reader gets the original alone.
    assert_eq!(show(Version::Transliteration), "民法");
}

#[test]
fn east_asian_text_is_upright_in_csl_m() {
    let layout = "<citation><layout><text variable='title' font-style='italic'/> \
                  <text variable='publisher' font-style='italic'/></layout></citation>";
    let items = r#"[{"id": 1, "title": "「民法」", "publisher": "民法 A"}]"#;
    let show = |version| show(version, "en-US", layout, items, &["1"], None).remove(0);
    assert_eq!(show("1.1mlz1"), "「民法」<i>民法 A</i>");
    assert_eq!(show("1.0"), "<i>「民法」</i><i>民法 A</i>");
}

const NAMES: &str = r#"[
    {"id": 1, "author": [
        {"family": "北野", "given": "武", "multi": {"main": "ja", "_key": {
            "ja-alalc97": {"family": "Kitano", "given": "Takeshi"},
            "en": {"family": "Beat", "given": "Tak"}}}},
        {"family": "Doe", "given": "Jane"}]},
    {"id": 2, "author": [
        {"literal": "東京大学", "multi": {"_key": {"en": {"literal": "University of Tokyo"}}}}]},
    {"id": 3, "author": [
        {"family": "北野", "given": "太郎", "multi": {"_key": {
            "ja-alalc97": {"family": "Kitano", "given": "Taro"}}}}]},
    {"id": 4, "author": [
        {"family": "北川", "given": "次郎", "multi": {"_key": {
            "ja-alalc97": {"family": "Kitano", "given": "Jiro"}}}}]}]"#;

fn names(version: &str, options: &str, name: &str, cites: &[&str]) -> Vec<String> {
    let wanted = Multilingual {
        persons: all_versions(),
        institutions: all_versions(),
        ..Multilingual::default()
    };
    let parts = format!(
        "<locale><style-options {options}/></locale><citation {name}><layout delimiter='; '>\
         <names variable='author'><name {name}/></names></layout></citation>"
    );
    let locale = "en-US-x-translit-ja-alalc97-x-translat-en";
    show(version, locale, &parts, NAMES, cites, Some(wanted))
}

#[test]
fn shows_several_versions_of_a_name() {
    let show = |name, cite| names("1.0", "", name, &[cite]).remove(0);
    assert_eq!(
        show("", "1"),
        "Takeshi Kitano (北野武) [Tak Beat], Jane Doe"
    );
    assert_eq!(show("form='short'", "1"), "Kitano (北野) [Beat], Doe");
    assert_eq!(
        show("prefix='-' initialize-with='.'", "1"),
        "-T. Kitano (北野武) [T. Beat], -J. Doe"
    );
    assert_eq!(show("", "2"), "東京大学 [University of Tokyo]");
}

#[test]
fn a_version_without_visible_parts_has_no_affixes() {
    let parts = "<citation><layout><names variable='committee'><name/>\
                 <institution stop-first='1' use-last='1'/></names>\
                 <text variable='title'/></layout></citation>";
    let items = r#"[{"id": 1, "title": "T", "committee": "A",
        "multi": {"_keys": {"committee": {"en": "B"}}}}]"#;
    let wanted = Multilingual {
        institutions: Versions {
            translation: around(" [", "]"),
            ..Versions::default()
        },
        ..Multilingual::default()
    };
    let locale = "en-US-x-translat-en";
    let texts = show("1.1mlz1", locale, parts, items, &["1"], Some(wanted));
    assert_eq!(texts, ["T"]);
}

#[test]
fn a_transliterated_name_keeps_its_order() {
    let options = "name-as-sort-order='ja'";
    let show = |name| names("1.1mlz1", options, name, &["1"]).remove(0);
    let expected = "Kitano Takeshi (北野武) [Tak Beat], Jane Doe";
    assert_eq!(show(""), expected);
    assert_eq!(
        show("initialize-with='.'"),
        expected.replace("Tak ", "T. ").replace("Jane", "J.")
    );
}

#[test]
fn compares_the_names_that_are_shown() {
    let parts = "<citation disambiguate-add-givenname='true'><layout>\
                 <names variable='author'><name form='short'/></names></layout></citation>";
    let names = |cites, main| {
        let persons = Versions {
            main,
            ..Versions::default()
        };
        let wanted = Multilingual {
            persons,
            ..Multilingual::default()
        };
        show("1.0", LOCALE, parts, NAMES, cites, Some(wanted))
    };
    let main = Version::Transliteration;
    assert_eq!(names(&["3"], main), ["Kitano"]);
    // Only the transliterations of the family names are the same.
    assert_eq!(names(&["3", "4"], main), ["Taro Kitano", "Jiro Kitano"]);
    assert_eq!(names(&["3", "4"], Version::Original), ["北野", "北川"]);
}

#[test]
fn changes_the_versions_of_an_open_document() {
    let parts = "<citation><sort><key variable='author'/></sort><layout delimiter='; '>\
                 <names variable='author'/></layout></citation>";
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>\
         <info><title>T</title><id>i</id></info>{parts}</style>"
    );
    let limits = Limits::default();
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &limits) else {
        panic!("not a style");
    };
    let items = r#"[
        {"id": 1, "author": [{"family": "A", "multi": {"_key": {"de": {"family": "Z"}}}}]},
        {"id": 2, "author": [{"family": "B", "multi": {"_key": {"de": {"family": "Y"}}}}]}]"#;
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits.clone());
    document.add_references(Reference::parse_all(items.as_bytes(), &limits).unwrap());
    let cites = vec![Cite::new("1"), Cite::new("2")];
    document.push_citation(Citation { cites, note: 1 }).unwrap();
    let translated = |sorting: &[&str]| Multilingual {
        translations: vec!["de".to_owned()],
        sorting: sorting.iter().map(|tag| (*tag).to_owned()).collect(),
        persons: Versions {
            main: Version::Translation,
            ..Versions::default()
        },
        ..Multilingual::default()
    };
    for (wanted, expected) in [
        (Multilingual::default(), "A; B"),
        // The order follows the original unless the user wants another one.
        (translated(&[]), "Z; Y"),
        (translated(&["de"]), "Y; Z"),
        (Multilingual::default(), "A; B"),
    ] {
        document.set_multilingual(wanted);
        document.update().unwrap();
        assert_eq!(document.citation(0), Some(expected));
    }
}
