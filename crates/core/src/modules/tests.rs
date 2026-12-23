use super::*;
use crate::document::{Citation, Cite, Document};
use crate::output::write::OutputFormat;
use crate::style::StyleFile;

const NAMESPACE: &str = "xmlns='http://purl.org/net/xbiblio/csl'";

fn style(preference: &str, macros: &str, layout: &str) -> Style {
    let xml = format!(
        "<style {NAMESPACE} class='in-text' version='1.1mlz1' et-al-min='2' et-al-use-first='1'>\
         <info><title>T</title><id>i</id></info>\
         <locale><style-options jurisdiction-preference='{preference}'/></locale>{macros}\
         <citation><layout>{layout}</layout></citation>\
         <bibliography><sort><key macro='juris-main'/></sort>\
         <layout><text variable='title'/></layout></bibliography></style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()) {
        Ok(StyleFile::Independent(style)) => *style,
        other => panic!("{other:?}"),
    }
}

/// A style that shows which macros were used.
fn simple(preference: &str) -> Style {
    let macros = "<macro name='juris-main'><text value='style'/></macro>\
                  <macro name='juris-tail'><text value='-tail'/></macro>\
                  <macro name='helper'><text value='-help'/></macro>";
    let layout = "<text macro='juris-main'/><text macro='juris-tail'/>";
    style(preference, macros, layout)
}

fn module(law_module: &str, macros: &str) -> String {
    format!(
        "<style {NAMESPACE} class='note' version='1.1mlz1' et-al-min='9' et-al-use-first='9'>\
         <info><title>T</title><id>other</id>{law_module}</info>{macros}\
         <citation><layout><text macro='juris-main'/></layout></citation></style>"
    )
}

/// A module that writes one word.
fn word(law_module: &str, word: &str) -> String {
    let main = format!("<macro name='juris-main'><text value='{word}'/></macro>");
    module(law_module, &main)
}

fn add(style: &mut Style, name: &str, xml: &str) -> Result<()> {
    style.add_module(name, xml.as_bytes(), &Limits::default())
}

fn references(json: &str) -> Vec<Reference> {
    Reference::parse_all(json.as_bytes(), &Limits::default()).unwrap()
}

/// Cites every reference once, and returns the order of the bibliography.
fn render(style: &Style, json: &str) -> (Vec<String>, Vec<String>) {
    let limits = Limits::default();
    let mut document = Document::new(style, None, &[], OutputFormat::Plain, limits);
    let references = references(json);
    let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).collect();
    document.add_references(references);
    for id in ids {
        let cites = vec![Cite::new(id)];
        document.push_citation(Citation { cites, note: 0 }).unwrap();
    }
    document.update().unwrap();
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap());
    let entries = document.bibliography().map(|entry| entry.id.to_owned());
    (citations.map(str::to_owned).collect(), entries.collect())
}

fn case(jurisdiction: &str) -> String {
    format!(
        r#"[{{"id": "1", "type": "legal_case", "title": "A", "jurisdiction": "{jurisdiction}"}}]"#
    )
}

#[test]
fn asks_for_modules() {
    let style = simple("a b ../x");
    let names = |json: &str| style.modules(None, &references(json));
    let expected = ["us", "us+ny", "us+ny-a", "us+ny-b", "us-a", "us-b"];
    assert_eq!(names(&case("US:ny ")), expected);
    assert_eq!(names(&case("coe.int")).len(), 6);
    let unsafe_codes = ["../etc", "a/b", "a::b", ".a", "é", "a\\\\b", "a b", ":"];
    for code in unsafe_codes {
        assert!(names(&case(code)).is_empty(), "{code}");
    }
    assert!(names(&case(&"a".repeat(200))).is_empty());
    // Without a jurisdiction, cases are from the United States.
    assert_eq!(names(&case("")), ["us", "us-a", "us-b"]);
    assert!(names(r#"[{"id": "1", "type": "book"}]"#).is_empty());
}

#[test]
fn chooses_the_closest_module() {
    let mut style = simple("a b");
    let render = |style: &Style, code: &str| render(style, &case(code)).0.concat();
    assert_eq!(render(&style, "us:ny"), "style-tail");
    add(&mut style, "us", &word("", "us")).unwrap();
    // What the module lacks stays empty.
    assert_eq!(render(&style, "us:ny:x"), "us");
    assert_eq!(render(&style, "de"), "us");
    add(&mut style, "us+ny", &word("", "ny")).unwrap();
    add(&mut style, "us-b", &word("", "us-b")).unwrap();
    assert_eq!(render(&style, "us:ny:x"), "ny");
    assert_eq!(render(&style, "us:ca"), "us-b");
    add(&mut style, "us+ny-a", &word("", "ny-a")).unwrap();
    assert_eq!(render(&style, "us:ny"), "ny-a");
    add(
        &mut style,
        "us+ny-b",
        &word("<law-module types='bill'/>", "ny-b"),
    )
    .unwrap();
    assert_eq!(render(&style, "us:ny"), "ny-a");
    let other = "<law-module types='none' fallback='us:ca'/>";
    add(&mut style, "us+fl", &word(other, "no")).unwrap();
    assert!(
        style
            .modules(None, &references(&case("us:fl")))
            .contains(&"us+ca".to_owned())
    );
    add(&mut style, "us+ca", &word("", "ca")).unwrap();
    assert_eq!(render(&style, "us:fl"), "ca");
    let book = r#"[{"id": "1", "type": "book", "jurisdiction": "us"}]"#;
    assert_eq!(self::render(&style, book).0.concat(), "style-tail");
}

#[test]
fn a_module_only_brings_macros() {
    let names = "<macro name='juris-main'><names variable='author'><name/></names></macro>";
    let mut style = simple("");
    let xml = names.to_owned()
        + "<macro name='juris-tail'><text macro='helper'/><text macro='own'/></macro>\
           <macro name='helper'><text value='no'/></macro>\
           <macro name='own'><text value='+own'/></macro>";
    add(&mut style, "us", &module("", &xml)).unwrap();
    assert_eq!((style.id(), style.uses_notes()), ("i", false));
    let item = r#"[{"id": "1", "type": "bill", "author": [{"family": "A"}, {"family": "B"}]}]"#;
    // The options that leave out "B" and the macro `helper` come from the style. The term
    // "et al." is empty without a locale.
    assert_eq!(render(&style, item).0.concat(), "A-help+own");
}

#[test]
fn sorts_by_macros_of_modules() {
    let mut style = simple("");
    let xml = "<macro name='juris-main'><text variable='volume'/></macro>";
    add(&mut style, "us", &module("", xml)).unwrap();
    let items = r#"[{"id": "a", "type": "bill", "volume": "9"}, {"id": "b", "type": "bill", "volume": "1"},
        {"id": "c", "type": "book"}]"#;
    assert_eq!(render(&style, items).1, ["b", "a", "c"]);
}

#[test]
fn an_open_document_can_get_modules() {
    let old = simple("");
    let mut new = old.clone();
    add(&mut new, "us", &word("", "us")).unwrap();
    let limits = Limits::default();
    let mut document = Document::new(&old, None, &[], OutputFormat::Plain, limits);
    document.add_references(references(&case("us")));
    let cites = vec![Cite::new("1")];
    document.push_citation(Citation { cites, note: 0 }).unwrap();
    document.update().unwrap();
    assert_eq!(document.citation(0), Some("style-tail"));
    document.set_style(&new, None, &[]);
    assert_eq!(document.update().unwrap().citations, [0]);
    assert_eq!(document.citation(0), Some("us"));
    assert_eq!(document.update().unwrap().citations, []);
}

#[test]
fn a_broken_module_changes_nothing() {
    let macros = "<macro name='juris-main'><text value='style'/></macro>\
                  <macro name='helper'><text macro='juris-tail'/></macro>";
    let mut style = style("", macros, "<text macro='juris-main'/>");
    let before = (
        style.modules.len(),
        style.strings.get(style.macros[0].name).to_owned(),
    );
    // Together with the style this is a circle.
    let circle = "<macro name='juris-tail'><text macro='helper'/></macro>";
    let deep = (0..200).map(|i| format!("<macro name='m{i}'><text macro='m{}'/></macro>", i + 1));
    for xml in [
        module("", circle),
        module("", &deep.collect::<String>()),
        module("", "<macro name='juris-main'><unknown/></macro>"),
        module("", "<macro/>"),
        "<style".to_owned(),
        "<locale/>".to_owned(),
        String::new(),
    ] {
        assert!(add(&mut style, "us", &xml).is_err(), "{xml}");
        assert_eq!(
            before,
            (
                style.modules.len(),
                style.strings.get(style.macros[0].name).to_owned()
            )
        );
        assert_eq!(render(&style, &case("us")).0, ["style"]);
    }
    add(&mut style, "us", &word("", "us")).unwrap();
    assert!(add(&mut style, "us", &word("", "us")).is_err());
}

#[test]
fn plain_styles_have_no_modules() {
    let xml = format!(
        "<style {NAMESPACE} class='note' version='1.0'><info><title>T</title><id>i</id></info>\
         <macro name='juris-main'><text value='a'/></macro>\
         <citation><layout><text macro='juris-main'/></layout></citation></style>"
    );
    let Ok(StyleFile::Independent(mut style)) =
        StyleFile::parse(xml.as_bytes(), &Limits::default())
    else {
        panic!("bad style");
    };
    assert!(style.modules(None, &references(&case("us"))).is_empty());
    assert!(add(&mut style, "us", &word("", "us")).is_err());
}
