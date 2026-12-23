//! CSL-M: cites that leave out what the cites next to them show.

use citeprocx::{Citation, Cite, Document, Limits, OutputFormat, Reference, StyleFile};

/// Three reports of one case, and another case.
const CASES: &str = r#"[
    {"id": 1, "title": "T", "volume": 1, "publisher": "P", "seeAlso": [2, "3"],
     "author": [{"family": "A"}], "issued": {"raw": "2000"}},
    {"id": 2, "title": "T", "volume": 2, "publisher": "P", "seeAlso": ["1", 3, {}, null],
     "author": [{"family": "A"}], "issued": {"raw": "2000"}},
    {"id": 3, "title": "T", "volume": 3, "publisher": "Q", "seeAlso": ["2", "1"],
     "author": [{"family": "B"}], "issued": {"raw": "2000-05"}},
    {"id": 4, "title": "T", "volume": 4, "publisher": "P"}]"#;

/// Renders citations, each one given by its ids. An id can have a locator.
fn show(layout: &str, citations: &[&str]) -> String {
    render(layout, "", citations).0
}

/// Returns the citations and the entries of the bibliography.
fn render(layout: &str, bibliography: &str, citations: &[&str]) -> (String, String) {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>\
         <info><title>T</title><id>i</id></info><citation><layout delimiter='; '>\
         <group delimiter=' '>{layout}</group></layout></citation>{bibliography}</style>"
    );
    let limits = Limits::default();
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &limits) else {
        panic!("not a style: {xml}");
    };
    let references = Reference::parse_all(CASES.as_bytes(), &limits).unwrap();
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
    document.add_references(references);
    for citation in citations {
        let cites = citation.split(' ').map(|cite| {
            let (id, locator) = cite.split_once('@').unwrap_or((cite, ""));
            Cite {
                locator: locator.to_owned(),
                ..Cite::new(id)
            }
        });
        let cites = cites.collect();
        document.push_citation(Citation { cites, note: 1 }).unwrap();
    }
    document.update().unwrap();
    let shown = (0..citations.len()).map(|i| document.citation(i).unwrap());
    let entries = document.bibliography().map(|entry| entry.text);
    let entries = entries.collect::<Vec<_>>().join(" | ");
    (shown.collect::<Vec<_>>().join(" | "), entries)
}

fn group(attributes: &str, variable: &str) -> String {
    format!("<group {attributes}><text variable='{variable}'/></group>")
}

const VOLUME: &str = "<text variable='volume'/>";

#[test]
fn a_series_shows_common_parts_once() {
    let first = group("parallel-first='title'", "title");
    let last = group("parallel-last='publisher'", "publisher");
    let layout = format!("{first}{VOLUME}{last}");
    for (cites, expected) in [
        ("1", "T 1 P"),
        ("1 2", "T 1; 2 P"),
        ("1 2 3", "T 1; 2 P; 3 Q"),
        // Reference 4 does not belong to the series.
        ("1 4 2", "T 1 P; T 4 P; T 2 P"),
        ("4 1 2", "T 4 P; T 1; 2 P"),
        // Another series begins.
        ("1 2 1 2", "T 1; 2 P; T 1; 2 P"),
        ("1 2 2", "T 1; 2 P; T 2 P"),
    ] {
        assert_eq!(show(&layout, &[cites]), expected, "{cites}");
    }
}

#[test]
fn all_variables_of_a_list_must_agree() {
    for (list, expected) in [
        ("title publisher", "T 1; 2; T 3"),
        ("author", "T 1; 2; T 3"),
        ("issued", "T 1; 2; T 3"),
        // Neither has a value.
        ("title genre", "T 1; 2; 3"),
        ("genre", "T 1; T 2; T 3"),
        ("unknown", "T 1; T 2; T 3"),
    ] {
        let first = group(&format!("parallel-first='{list}'"), "title");
        let layout = format!("{first}{VOLUME}");
        assert_eq!(show(&layout, &["1 2 3"]), expected, "{list}");
    }
    let both = group("parallel-last='title' parallel-first='title'", "title");
    assert_eq!(show(&format!("{both}{VOLUME}"), &["1 2 3"]), "T 1; 2; 3");
}

#[test]
fn a_cite_can_move_a_part_to_the_front() {
    let last = group("parallel-last='publisher'", "publisher");
    let moved = "<choose><if variable='volume'><group parallel-last-to-first='publisher'>\
                 <text variable='volume'/></group></if></choose>";
    assert_eq!(show(&format!("{moved}{last}"), &["1 2 3"]), "1 P; 2; 3 Q");
}

#[test]
fn without_a_series_a_part_is_not_repeated() {
    let layout = group("no-repeat='title'", "title") + VOLUME;
    assert_eq!(show(&layout, &["4 1", "1"]), "T 4; 1 | T 1");
    assert_eq!(show(&layout, &["1 2"]), "T 1; T 2");
}

#[test]
fn a_series_has_its_own_delimiter() {
    let both = "parallel-delimiter-override='=' parallel-delimiter-override-on-suppress='+'";
    let layout = |attributes: &str| group(attributes, "publisher") + VOLUME;
    for (attributes, expected) in [
        ("parallel-delimiter-override='='", "P 1=P 2=Q 3; P 4"),
        (both, "P 1=P 2=Q 3; P 4"),
        (
            &format!("parallel-first='publisher' {both}"),
            "P 1+2=Q 3; P 4",
        ),
    ] {
        assert_eq!(show(&layout(attributes), &["1 2 3 4"]), expected);
    }
    let no_repeat = layout("no-repeat='publisher' parallel-delimiter-override='='");
    assert_eq!(show(&no_repeat, &["4 1"]), "P 4=1");
}

#[test]
fn a_series_counts_as_one_cite_for_ibid() {
    let layout = "<choose><if position='ibid-with-locator'><text value='ibid+'/></if>\
                  <else-if position='ibid'><text value='ibid'/></else-if>\
                  <else><text variable='volume'/></else></choose>";
    let layout = &(layout.to_owned() + "<group parallel-first='title'><text value='.'/></group>");
    assert_eq!(show(layout, &["1@5 2@6 1@7 2@8"]), "1 .; 2; ibid+ .; 2");
    assert_eq!(show(layout, &["1 2 1"]), "1 .; 2; ibid .");
    assert_eq!(show(layout, &["1 4 1"]), "1 .; 4 .; 1 .");
}

#[test]
fn a_series_has_one_entry() {
    let group = group("parallel-first='title'", "title");
    let number = "<text variable='citation-number' suffix='.'/>";
    let entry = format!("<group delimiter=' '>{number}{group}{VOLUME}</group>");
    let bibliography = format!("<bibliography><layout suffix='!'>{entry}</layout></bibliography>");
    let entries = |citations: &[&str]| render(&group, &bibliography, citations).1;
    assert_eq!(entries(&["1 2 3", "4"]), "1. T 1, 1. 2, 1. 3! | 2. T 4!");
    // It does not matter how they are cited elsewhere.
    assert_eq!(entries(&["2", "1 2", "1"]), "1. T 1, 1. 2!");
    assert_eq!(entries(&["1 2", "1 3"]), "1. T 1, 1. 2, 1. 3!");
    // The first one of a series keeps its entry.
    assert_eq!(entries(&["2 3", "1 2"]), "1. T 2, 1. 3! | 2. T 1!");
    assert_eq!(entries(&["1", "2"]), "1. T 1! | 2. T 2!");
    assert_eq!(entries(&["1 4 2"]), "1. T 1! | 2. T 4! | 3. T 2!");
    // The style has nothing for a series.
    let plain = bibliography.replace("parallel-first='title'", "");
    let entries = render(VOLUME, &plain, &["1 2"]).1;
    assert_eq!(entries, "1. T 1! | 2. T 2!");
    let delimiter = "parallel-first='title' parallel-delimiter-override=' ='";
    let other = bibliography.replace("parallel-first='title'", delimiter);
    assert_eq!(render(VOLUME, &other, &["1 2"]).1, "1. T 1 =1. 2!");
}
