//! Fields that the data has in several languages.

use citeprocx::{
    Citation, Cite, Document, Limits, Multilingual, OutputFormat, Reference, StyleFile,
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

#[test]
fn sorts_by_another_version() {
    let items = r#"[
        {"id": 1, "title": "A", "multi": {"_keys": {"title": {"ja-Hrkt": "う"}}}},
        {"id": 2, "title": "B", "multi": {"_keys": {"title": {"ja-Hrkt": "あ"}}}}]"#;
    let parts = "<citation><sort><key variable='title'/></sort>\
                 <layout delimiter=' '><text variable='title'/></layout></citation>";
    let sorted = |locale, wanted| show("1.0", locale, parts, items, &["1 2"], wanted).remove(0);
    assert_eq!(sorted("en-US", None), "A B");
    assert_eq!(sorted("en-US-x-sort-ja-Hrkt", None), "B A");
    let wanted = Multilingual {
        sorting: vec!["JA-Hrkt".to_owned()],
        ..Multilingual::default()
    };
    assert_eq!(sorted("en-US", Some(wanted)), "B A");
}
