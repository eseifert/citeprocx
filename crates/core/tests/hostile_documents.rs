//! Documents whose references are made to cause as much work as possible.
//!
//! Every test has many references that look alike. Work that grows with the
//! square of their number would take minutes.

use std::time::{Duration, Instant};

use citeprocx::{
    Citation, Cite, Document, Error, ErrorKind, Limits, OutputFormat, Reference, Style, StyleFile,
};

const OPTIONS: &str = "et-al-min='3' et-al-use-first='1' disambiguate-add-names='true' \
    disambiguate-add-givenname='true' disambiguate-add-year-suffix='true'";

fn style(options: &str) -> Box<Style> {
    let names = "<names variable='author'><name form='short' initialize-with='.'/></names>";
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>\
         <info><title>t</title><id>t</id></info><citation {OPTIONS} {options}>\
         <layout delimiter='; '>{names}<date variable='issued'><date-part name='year'/></date>\
         <choose><if disambiguate='true'><text variable='genre'/></if></choose></layout>\
         </citation><bibliography subsequent-author-substitute='-'>\
         <sort><key variable='author'/></sort><layout>{names}</layout></bibliography></style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()) {
        Ok(StyleFile::Independent(style)) => style,
        other => panic!("{other:?}"),
    }
}

/// Cites all references at once and one by one. Returns the size of all texts.
fn render(options: &str, references: &[String]) -> Result<usize, Error> {
    render_within(options, references, Limits::default())
}

fn render_within(options: &str, references: &[String], limits: Limits) -> Result<usize, Error> {
    let json = format!("[{}]", references.join(","));
    let references = Reference::parse_all(json.as_bytes(), &Limits::default())?;
    let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).collect();
    let style = style(options);
    let mut document = Document::new(&style, None, &[], OutputFormat::Html, limits);
    document.add_references(references);
    let all = ids.iter().map(Cite::new).collect();
    document.push_citation(Citation {
        cites: all,
        note: 0,
    })?;
    for id in &ids {
        let cites = vec![Cite::new(id)];
        document.push_citation(Citation { cites, note: 0 })?;
    }
    let start = Instant::now();
    let result = document.update();
    let taken = start.elapsed();
    // This is ample even for a slow machine without optimization.
    assert!(taken < Duration::from_secs(20), "{options}: {taken:?}");
    result?;
    let citations = (0..document.citation_count()).filter_map(|i| document.citation(i));
    let entries = document.bibliography().map(|entry| entry.text);
    Ok(citations.chain(entries).map(str::len).sum())
}

fn reference(id: usize, names: &str) -> String {
    format!(r#"{{"id": {id}, "author": [{names}], "issued": {{"date-parts": [[2000]]}}}}"#)
}

fn name(family: usize, given: usize) -> String {
    format!(r#"{{"family": "N{family}", "given": "A{given}"}}"#)
}

#[test]
fn equal_references() {
    let references: Vec<String> = (0..4_000).map(|id| reference(id, &name(0, 0))).collect();
    for options in [
        "collapse='year-suffix-ranged'",
        "collapse='year'",
        "givenname-disambiguation-rule='all-names'",
    ] {
        assert!(render(options, &references).unwrap() > 20_000, "{options}");
    }
}

#[test]
fn authors_with_the_same_family_name() {
    let references: Vec<String> = (0..4_000).map(|id| reference(id, &name(0, id))).collect();
    for options in ["", "givenname-disambiguation-rule='primary-name'"] {
        assert!(render(options, &references).unwrap() > 20_000, "{options}");
    }
}

#[test]
fn long_lists_that_only_differ_at_the_end() {
    let shared: Vec<String> = (0..2_000).map(|i| name(i, 0)).collect();
    let shared = shared.join(",");
    let references = (0..20).map(|id| reference(id, &format!("{shared},{}", name(9_999, id))));
    let references: Vec<String> = references.collect();
    assert!(render("", &references).unwrap() > 20_000);
}

#[test]
fn sets_that_only_split_one_by_one() {
    // The reference with the number n differs from the others in name n only,
    // so each name makes it necessary to render all that are left again.
    let count = 150;
    let references: Vec<String> = (0..count)
        .map(|id| {
            let names: Vec<String> = (0..count).map(|i| name(i, usize::from(i == id))).collect();
            reference(id, &names.join(","))
        })
        .collect();
    // The default limit needs more references and takes seconds in a debug
    // build.
    let limits = Limits {
        disambiguation_steps: 200_000,
        average_disambiguation_steps: 0,
        ..Limits::default()
    };
    let error = render_within("", &references, limits).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Limit);
    assert!(error.message().contains("tell the cites apart"), "{error}");
}
