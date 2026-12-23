use crate::document::{Citation, Cite, Document};
use crate::error::Limits;
use crate::output::write::OutputFormat;
use crate::reference::Reference;
use crate::style::{Style, StyleFile};

const SUFFIX: &str = "disambiguate-add-year-suffix='true'";
const YEAR: &str = "<date variable='issued'><date-part name='year'/></date>";
const AUTHOR: &str = "<names variable='author'><name form='short'/></names>";

fn style(options: &str, citation: &str, bibliography: &str) -> Box<Style> {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>\
         <info><title>T</title><id>i</id></info>\
         <citation {options}><layout delimiter='; '>{citation}</layout></citation>\
         <bibliography>{bibliography}</bibliography></style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()) {
        Ok(StyleFile::Independent(style)) => style,
        other => panic!("{other:?}"),
    }
}

/// Makes a reference from its id, title, names and year. The names look like
/// `Doe J.; Roe R.`.
fn reference(id: usize, line: &str) -> Reference {
    let mut parts = line.split(" | ");
    let mut next = || parts.next().unwrap();
    let title = next();
    let names: Vec<String> = next()
        .split("; ")
        .map(|name| {
            let (family, given) = name.split_once(' ').unwrap_or((name, ""));
            format!(r#"{{"family": "{family}", "given": "{given}"}}"#)
        })
        .collect();
    let json = format!(
        r#"{{"id": {id}, "title": "{title}", "author": [{}], "year-suffix": "x",
             "accessed": {{"date-parts": [[{}]]}}, "issued": {{"date-parts": [[{}]]}}}}"#,
        names.join(","),
        1000 + id,
        next(),
    );
    let references = Reference::parse_all(json.as_bytes(), &Limits::default());
    references.unwrap().remove(0)
}

fn document<'a>(style: &'a Style, references: &[&str]) -> Document<'a> {
    let format = OutputFormat::Plain;
    let mut document = Document::new(style, None, &[], format, Limits::default());
    for (id, line) in references.iter().enumerate() {
        document.add_references([reference(id, line)]);
        let cites = vec![Cite::new(id.to_string())];
        document.push_citation(Citation { cites, note: 0 }).unwrap();
    }
    document.update().unwrap();
    document
}

fn citations(document: &Document) -> Vec<String> {
    let all = (0..document.citation_count()).map(|i| document.citation(i));
    all.map(|text| text.unwrap().to_owned()).collect()
}

fn entries(document: &Document) -> Vec<String> {
    document.bibliography().map(|e| e.text.to_owned()).collect()
}

#[test]
fn year_suffixes_follow_the_bibliography() {
    let sort = format!(
        "<sort><key variable='title'/></sort><layout>\
         <text variable='title'/> {YEAR}</layout>"
    );
    let style = style(SUFFIX, &format!("{AUTHOR}{YEAR}"), &sort);
    let mut document = document(
        &style,
        &[
            "C | A | 2000",
            "B | A | 2000",
            "D | A | 2001",
            "A | A | 2000",
        ],
    );
    assert_eq!(
        citations(&document),
        ["A2000c", "A2000b", "A2001", "A2000a"]
    );
    assert_eq!(entries(&document), ["A2000a", "B2000b", "C2000c", "D2001"]);

    // The letters change as soon as one of the references is gone.
    document.remove_citation(3).unwrap();
    let changes = document.update().unwrap();
    assert_eq!(citations(&document), ["A2000b", "A2000a", "A2001"]);
    assert_eq!(changes.citations, [0, 1]);
}

#[test]
fn an_element_for_the_suffix_replaces_the_default_place() {
    let references = ["A | A | 2000", "B | A | 2000"];
    let citation = format!("{YEAR}<text variable='year-suffix' prefix='-'/>");
    let style = style(SUFFIX, &citation, &format!("<layout>{YEAR}</layout>"));
    let document = document(&style, &references);
    assert_eq!(citations(&document), ["2000-a", "2000-b"]);
    assert_eq!(entries(&document), ["2000", "2000"]);
}

#[test]
fn the_date_of_a_visit_does_not_count() {
    let visit = "<date variable='accessed' suffix=' '><date-part name='year'/></date>";
    let style = style(SUFFIX, &format!("{visit}{YEAR}"), "<layout/>");
    let document = document(&style, &["A | A | 2000", "B | A | 2000"]);
    assert_eq!(citations(&document), ["1000 2000a", "1001 2000b"]);
}

#[test]
fn suffixes_need_the_option() {
    let citation = format!("{YEAR}<text variable='year-suffix'/>");
    let style = style("", &citation, "<layout/>");
    let document = document(&style, &["A | A | 2000", "B | A | 2000"]);
    assert_eq!(citations(&document), ["2000", "2000"]);
}
