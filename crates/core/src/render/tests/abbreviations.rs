//! The short forms that users choose.

use super::*;
use crate::abbreviations::Abbreviations;

const LISTS: &str = r##"{
    "default": {
        "container-title": {"Long Journal": "L. J.", "Reports": "!genre,publisher>>>Rep.",
            "N.Y.S.": "!authority:N.Y.,genre>>>N.Y.S.", "Series": "#2>>>S."},
        "title": {"Long Title": "Long"},
        "number": {"2nd volume": "2"},
        "place": {"US": "United States"},
        "hereinafter": {"1": "Here"},
        "classic": {"Ann Doe, Court, Long Title": "Classic"},
        "institution-entire": {"Court|Division": "C. Div."},
        "institution-part": {"Court": "Ct.|x", "Corp.|Unit": "CU", "Press": "P."}
    },
    "us": {"container-title": {"Long Journal": "US L. J."}}
}"##;

fn shorten(version: &str, item: &str, layout: &str) -> String {
    let limits = Limits::default();
    let style = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='{version}'>\
         <info><title>T</title><id>i</id></info>\
         <citation><layout>{layout}</layout></citation></style>"
    );
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let merge = |lang: &Lang| Locale::merge(lang, &[], &[]);
    let mut setup = Setup::new(&style, &Lang::default(), merge, limits.clone());
    setup.abbreviations = Some(Abbreviations::parse(LISTS.as_bytes(), &limits).unwrap());
    let item = format!(r#"{{"id": "1", "type": "book", {item}}}"#);
    let references = Reference::parse_all(item.as_bytes(), &limits).unwrap();
    let mut out = Buffer::default();
    let nodes = style.citation.layouts[0].nodes.clone();
    let item = Item::new(&references[0]);
    render(&setup, &item, nodes, &mut Memory::default(), &mut out).unwrap();
    out.text
}

#[test]
fn shortens_variables() {
    let journal = r#""container-title": "Long Journal", "journalAbbreviation": "own""#;
    let title = r#""title": "Long Title", "volume": "2nd volume", "publisher": "Press""#;
    for (item, variable, expected) in [
        (journal, "container-title' form='short", "L. J."),
        (journal, "container-title", "Long Journal"),
        (journal, "container-title-short", "L. J."),
        (title, "title' form='short", "Long"),
        (title, "title-short", "Long"),
        (title, "volume", "2"),
        (title, "publisher' form='short", "P."),
        (title, "publisher", "Press"),
        (
            r#""jurisdiction": "us:ny""#,
            "country' form='short",
            "United States",
        ),
        (
            r#""container-title": "Other", "journalAbbreviation": "O""#,
            "container-title' form='short",
            "O",
        ),
    ] {
        let layout = format!("<text variable='{variable}'/>");
        for version in ["1.0", "1.1mlz1"] {
            if version == "1.0" && variable.starts_with("country") {
                continue;
            }
            assert_eq!(shorten(version, item, &layout), expected, "{variable}");
        }
    }
    let american = format!(r#"{journal}, "jurisdiction": "us:ny""#);
    let layout = "<text variable='container-title' form='short'/>";
    assert_eq!(shorten("1.1mlz1", &american, layout), "US L. J.");
}

#[test]
fn conditions_know_the_short_forms() {
    let layout = "<choose><if variable='title-short hereinafter' is-numeric='volume'>\
                  <text variable='hereinafter'/></if></choose>";
    let item = r#""title": "Long Title", "volume": "2nd volume""#;
    assert_eq!(shorten("1.1mlz1", item, layout), "Here");
}

#[test]
fn a_short_form_can_make_variables_superfluous() {
    let item = r#""container-title": "Reports", "genre": "G", "publisher": "P""#;
    let genre = "<text variable='genre'/>";
    let journal = "<text variable='container-title' form='short'/>";
    let layout = format!("{genre}{journal}{genre}<text variable='publisher'/>");
    assert_eq!(shorten("1.0", item, &layout), "GRep.");
}

#[test]
fn a_short_form_can_make_a_part_of_an_institution_superfluous() {
    let journal = "<text variable='container-title' form='short' suffix=' '/>";
    let court = |parts: &str| {
        format!(
            "<names variable='authority'><institution institution-parts='{parts}'/></names>\
             <text variable='genre'/>"
        )
    };
    let (short, long) = (court("short"), court("long"));
    for (authority, layout, expected) in [
        ("N.Y. Ct.", format!("{journal}{short}"), "N.Y.S. Ct."),
        (
            "Ct. N.Y. App.",
            format!("{journal}{short}"),
            "N.Y.S. Ct. App.",
        ),
        ("Cal. Ct.", format!("{journal}{short}"), "N.Y.S. Cal. Ct."),
        ("N.Y. Ct.", format!("{journal}{long}"), "N.Y.S. N.Y. Ct."),
        // Only what follows changes.
        ("N.Y. Ct.", format!("{short}{journal}"), "N.Y. Ct.GN.Y.S. "),
    ] {
        let item =
            format!(r#""container-title": "N.Y.S.", "genre": "G", "authority": "{authority}""#);
        assert_eq!(shorten("1.1mlz1", &item, &layout), expected);
    }
}

#[test]
fn conditions_can_ask_for_the_number_of_a_short_form() {
    let journal = "<text variable='container-title' form='short'/>";
    for (title, expected) in [("Series", "2 S."), ("Long Journal", "1 L. J.")] {
        let item = format!(r#""container-title": "{title}""#);
        let layout = format!(
            "<choose><if cite-form='2'><text value='2 '/></if>\
             <else><text value='1 '/></else></choose>{journal}"
        );
        assert_eq!(shorten("1.1mlz1", &item, &layout), expected);
    }
}

#[test]
fn shortens_institutions() {
    let court = r#""author": [{"literal": "Court|Division"}]"#;
    let corporation = r#""author": [{"literal": "Corp.|Unit"}]"#;
    let part = "<institution-part name='long' if-short='true' prefix=' (' suffix=')'/>";
    for (item, institution, expected) in [
        (court, "<institution/>", "Court, Division"),
        (court, "<institution form='short'/>", "C. Div."),
        (
            court,
            "<institution institution-parts='short'/>",
            "Ct., x, Division",
        ),
        (
            court,
            "<institution institution-parts='short' use-first='1'/>",
            "Ct.",
        ),
        (
            corporation,
            "<institution institution-parts='short' use-first='1'/>",
            "CU",
        ),
        (corporation, "<institution form='short'/>", "CU"),
        (
            corporation,
            &format!(
                "<institution institution-parts='short-long' use-last='1'>{part}</institution>"
            ),
            "CU  (Unit)",
        ),
        (
            corporation,
            "<institution institution-parts='long-short'/>",
            "Corp., Unit CU",
        ),
    ] {
        let layout = format!("<names variable='author'><name/>{institution}</names>");
        assert_eq!(shorten("1.1mlz1", item, &layout), expected, "{institution}");
    }
}

#[test]
fn a_classic_has_one_name_for_authors_and_title() {
    let item = r#""type": "classic", "title": "Long Title", "volume": "3",
        "author": [{"family": "Doe", "given": "Ann"}, {"literal": "Court"}]"#;
    let layout = "<names variable='author'/><text variable='title' prefix='-'/>\
                  <text variable='volume' prefix=' '/>";
    assert_eq!(shorten("1.1mlz1", item, layout), "Classic 3");
}
