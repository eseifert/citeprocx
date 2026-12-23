//! Styles, references and lists of short forms in CSL-M that want too much.
//! All of them must end quickly, with a text or with a limit.

use std::fmt::Write;
use std::time::{Duration, Instant};

use citeprocx::{
    Abbreviations, Citation, Cite, Document, ErrorKind, Limits, Multilingual, OutputFormat,
    Reference, StyleFile, Version, Versions,
};

const LAYOUT: &str = "<group delimiter=', '>\
    <names variable='author authority'><name/><institution institution-parts='short-long' \
    use-first='1' use-last='1' delimiter=', '/></names>\
    <group parallel-first='title'><text variable='title' text-case='title'/></group>\
    <text variable='container-title' form='short'/>\
    <number variable='number' substring='-3'/><number variable='page'/><label variable='locator'/>\
    <number variable='locator'/><date variable='issued' form='text'/>\
    <group subgroup-delimiter='; ' delimiter=': '><text variable='publisher-place'/>\
    <text variable='publisher'/></group></group>\
    <alternative prefix=' (' suffix=')'><alternative-text/></alternative>";

/// Renders the references together and one by one, and fails if that is slow.
fn check(what: &str, json: &str, lists: &str) {
    let limits = Limits::default();
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>\
         <info><title>T</title><id>i</id></info>\
         <locale><style-options skip-words='of,the,a'/></locale>\
         <citation><layout delimiter='; '>{LAYOUT}</layout></citation>\
         <bibliography consolidate-containers='chapter'><layout>{LAYOUT}</layout></bibliography>\
         </style>"
    );
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let start = Instant::now();
    let references = Reference::parse_all(json.as_bytes(), &limits).unwrap();
    let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).collect();
    let mut document = Document::new(&style, None, &[], OutputFormat::Html, limits.clone());
    document.add_references(references);
    document.set_abbreviations(Abbreviations::parse(lists.as_bytes(), &limits).unwrap());
    let affixes = || Some(["[".to_owned(), "]".to_owned()]);
    let versions = Versions {
        main: Version::Transliteration,
        original: affixes(),
        translation: affixes(),
        ..Versions::default()
    };
    document.set_multilingual(Multilingual {
        transliterations: vec!["ja-alalc97".to_owned()],
        translations: vec!["en".to_owned()],
        persons: versions.clone(),
        titles: versions,
        ..Multilingual::default()
    });
    let cite = |id: &String| Cite {
        locator: "1".to_owned(),
        ..Cite::new(id)
    };
    let mut push = |cites| document.push_citation(Citation { cites, note: 1 }).unwrap();
    push(ids.iter().map(cite).collect());
    ids.iter().for_each(|id| push(vec![cite(id)]));
    if let Err(error) = document.update() {
        assert_eq!(error.kind(), ErrorKind::Limit, "{what}");
    }
    // The tests are not optimized. In a release build this takes a fraction.
    let time = start.elapsed();
    assert!(time < Duration::from_secs(10), "{what}: {time:?}");
}

#[test]
fn long_fields() {
    for piece in [
        "a ",
        "|",
        ";",
        "x; ",
        "vol. 1 & ",
        "1-",
        "the of ",
        "</i>",
        "民",
    ] {
        let text = piece.repeat(30_000 / piece.len());
        let json = format!(
            r#"[{{"id": "1", "type": "legal_case", "jurisdiction": "{text}", "title": "{text}",
            "authority": "{text}", "container-title": "{text}", "number": "{text}",
            "page": "{text}", "publisher": "{text}", "publisher-place": "{text}",
            "language": "{text}", "note": "alt-title: {text}",
            "author": [{{"literal": "{text}"}}, {{"family": "{text}", "given": "{text}"}}],
            "multi": {{"_keys": {{"title": {{"en": "{text}", "ja-alalc97": "{text}"}}}}}}}}]"#
        );
        let lists = format!(r#"{{"default": {{"container-title": {{"{text}": "{text}"}}}}}}"#);
        check(piece, &json, &lists);
    }
}

#[test]
fn many_institutions_and_short_forms() {
    let authors = r#"{"literal": "A|B|C"}, {"family": "D"},"#.repeat(3_000);
    let json = format!(r#"[{{"id": "1", "author": [{authors} {{"family": "E"}}]}}]"#);
    let mut lists = r#"{"default": {"institution-part": {"#.to_owned();
    for i in 0..20_000 {
        write!(lists, r#""{i}": "!authority>>>x{i}", "#).unwrap();
    }
    lists.push_str(r#""A": "!authority,title>>>B"}}}"#);
    check("institutions", &json, &lists);
}

#[test]
fn one_long_series_of_parallel_cites() {
    let count = 1_000;
    let mut json = "[".to_owned();
    for i in 0..count {
        // Every case refers to all others.
        let all: Vec<String> = (0..count).step_by(10).map(|i| format!("\"{i}\"")).collect();
        let comma = if i == 0 { "" } else { "," };
        write!(
            json,
            r#"{comma}{{"id": "{i}", "type": "legal_case", "title": "T", "container-title": "R{i}",
            "seeAlso": [{}]}}"#,
            all.join(",")
        )
        .unwrap();
    }
    json.push(']');
    check("parallel", &json, "{}");
}
