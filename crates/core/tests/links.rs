//! Links from addresses and identifiers.

use citeprocx::{
    Citation, Cite, Document, Limits, Locale, OutputFormat, Reference, Style, StyleFile,
};

const LOCALE: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'>\
    <style-options punctuation-in-quote='true'/><terms>\
    <term name='open-quote'>“</term><term name='close-quote'>”</term></terms></locale>";

const DATA: &str = r#"[{"id": "a", "type": "book", "title": "On https://title.org", "PMID": "12",
    "PMCID": "PMC3", "URL": "https://Example.org/a?b=1&c=2", "DOI": "10.1000/A.<b>"}]"#;

fn style(layout: &str) -> Style {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>\
         <info><title>T</title><id>i</id></info>\
         <citation><layout>{layout}</layout></citation>\
         <bibliography><layout suffix='.'>{layout}</layout></bibliography></style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()).unwrap() {
        StyleFile::Independent(style) => *style,
        _ => panic!("dependent"),
    }
}

/// The text of a citation and of an entry.
fn both(layout: &str, data: &str, format: OutputFormat, links: bool) -> [String; 2] {
    let (style, limits) = (style(layout), Limits::default());
    let locale = Locale::parse(LOCALE.as_bytes(), &limits).unwrap();
    let mut document = Document::new(&style, None, &[&locale], format, limits.clone());
    document.set_links(links);
    document.add_references(Reference::parse_all(data.as_bytes(), &limits).unwrap());
    let cites = vec![Cite::new("a")];
    document.push_citation(Citation { cites, note: 0 }).unwrap();
    document.update().unwrap();
    let entry = document.bibliography().next().unwrap();
    [document.citation(0).unwrap(), entry.text].map(str::to_owned)
}

fn show(layout: &str, data: &str, format: OutputFormat, links: bool) -> String {
    let [citation, entry] = both(layout, data, format, links);
    // Only the entry has a suffix.
    assert_eq!(format!("{citation}."), entry);
    citation
}

fn html(layout: &str) -> String {
    show(layout, DATA, OutputFormat::Html, true)
}

#[test]
fn identifiers_become_links() {
    let url = "<a href=\"https://Example.org/a?b=1&#38;c=2\">https://Example.org/a?b=1&#38;c=2</a>";
    let doi = "<a href=\"https://doi.org/10.1000/A.%3Cb%3E\">";
    let encoded = "10.1000/A.%3Cb%3E</a>";
    let plain = "10.1000/A.&#60;b&#62;</a>";
    for (layout, expected) in [
        (
            "<text variable='URL' prefix='&lt;' suffix='>'/>",
            format!("&#60;{url}&#62;"),
        ),
        (
            "<text variable='DOI' prefix='doi: '/>",
            format!("doi: {doi}{plain}"),
        ),
        (
            "<text variable='DOI' prefix='DOI: https://doi.org/' suffix=')'/>",
            format!("DOI: {doi}https://doi.org/{encoded})"),
        ),
        (
            "<text variable='PMID' prefix='PMID: '/>",
            "PMID: <a href=\"https://www.ncbi.nlm.nih.gov/pubmed/12\">12</a>".into(),
        ),
        (
            "<text variable='PMCID'/>",
            "<a href=\"https://www.ncbi.nlm.nih.gov/pmc/articles/PMC3\">PMC3</a>".into(),
        ),
        ("<text variable='title'/>", "On https://title.org".into()),
    ] {
        assert_eq!(html(layout), expected, "{layout}");
    }
}

#[test]
fn links_go_together_with_formats() {
    let doi = "<a href=\"https://doi.org/10.1000/A.%3Cb%3E\">";
    let id = "10.1000/A.%3Cb%3E";
    for (layout, expected) in [
        (
            "<text variable='DOI' prefix='https://doi.org/' font-style='italic' display='block'/>",
            format!("<div class=\"csl-block\">{doi}https://doi.org/<i>{id}</i></a>.</div>"),
        ),
        (
            "<text variable='DOI' prefix='https://doi.org/' font-weight='bold' display='block' \
             strip-periods='true' suffix=')'/>",
            format!("<div class=\"csl-block\">{doi}https://doi.org/<b>{id}</b></a>).</div>"),
        ),
        (
            "<text variable='PMID' quotes='true' font-style='italic'/><text value=', x'/>",
            "“<i><a href=\"https://www.ncbi.nlm.nih.gov/pubmed/12\">12</a>,</i>” x.".into(),
        ),
    ] {
        let [_, entry] = both(layout, DATA, OutputFormat::Html, true);
        assert_eq!(entry, expected, "{layout}");
    }
    // Other letters would lead to another page.
    let url = show("<text variable='URL'/>", DATA, OutputFormat::Html, true);
    for case in ["lowercase", "uppercase", "title"] {
        let layout = format!("<text variable='URL' text-case='{case}'/>");
        assert_eq!(html(&layout), url);
    }
}

#[test]
fn nothing_else_becomes_a_link() {
    let layout = "<group delimiter=' '><text variable='URL'/><text variable='DOI'/>\
        <text variable='PMID'/><text variable='PMCID'/></group>";
    let data = r#"{"id": "a", "type": "book", "URL": "javascript:alert(1)", "DOI": "n/a",
        "PMID": "<i>1</i>", "PMCID": "\" onclick=\"x"}"#;
    let expected = "javascript:alert(1) n/a <i>1</i> “ onclick=”x";
    assert_eq!(show(layout, data, OutputFormat::Html, true), expected);
    let without = show(layout, DATA, OutputFormat::Html, false);
    assert!(!without.contains("<a "), "{without}");
    let plain = show(layout, DATA, OutputFormat::Plain, true);
    assert_eq!(plain, show(layout, DATA, OutputFormat::Plain, false));
}

#[test]
fn links_can_be_turned_on_and_off() {
    let (first, second) = (
        style("<text variable='PMID'/>"),
        style("<text variable='URL'/>"),
    );
    let limits = Limits::default();
    let mut document = Document::new(&first, None, &[], OutputFormat::Html, limits.clone());
    document.add_references(Reference::parse_all(DATA.as_bytes(), &limits).unwrap());
    document.set_uncited(["a"]).unwrap();
    document.update().unwrap();
    let entry = |document: &Document| document.bibliography().next().unwrap().text.to_owned();
    assert_eq!(entry(&document), "12.");
    document.set_links(true);
    assert_eq!(document.update().unwrap().entries, [0]);
    assert!(entry(&document).ends_with("12</a>."));
    // Another style leaves the setting as it is.
    document.set_style(&second, None, &[]);
    document.update().unwrap();
    assert!(entry(&document).starts_with("<a href=\"https://E"));
    document.set_links(false);
    document.update().unwrap();
    assert!(!entry(&document).contains("<a "));
}
