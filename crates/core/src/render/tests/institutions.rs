//! Names of institutions in CSL-M.

use super::*;

/// Renders the authors of a legal case, given as JSON.
fn authors(names: &str, item: &str) -> String {
    let item = format!(r#"{{"id": "1", "type": "legal_case", {item}}}"#);
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
                  <term name='and'>and</term><term name='editor'>ed.</term></terms></locale>";
    let limits = Limits::default();
    let locator = ("", Term::Page);
    render_cite("1.1mlz1", locale, &item, locator, "", names, &limits).unwrap()
}

fn institution(attributes: &str, names: &str) -> String {
    let layout = format!("<names variable='author'><name/><institution {attributes}/></names>");
    authors(&layout, &format!(r#""author": [{names}]"#))
}

const COURT: &str = r#"{"literal": "A| B||C|D"}"#;
const PERSON: &str = r#"{"family": "P", "given": "G"}"#;

#[test]
fn chooses_the_parts_of_an_institution() {
    for (attributes, expected) in [
        ("", "A, B, C, D"),
        ("use-first='1'", "A"),
        ("use-last='2'", "C, D"),
        ("use-first='2' use-last='1'", "A, B, D"),
        ("use-first='3' use-last='3'", "A, B, C, D"),
        ("use-first='0'", "A, B, C, D"),
        ("stop-first='1'", "A, B, C, D"),
        ("stop-first='2' use-last='3'", "C, D"),
        ("stop-first='1' use-last='1'", "D"),
        ("stop-first='9' use-last='1'", ""),
        ("use-first='1' use-last='1' reverse-order='true'", "D, A"),
        ("substitute-use-first='1' use-last='1'", "A, D"),
        ("delimiter='; ' use-last='2'", "C; D"),
        ("delimiter='; ' part-separator='/'", "A/B/C/D"),
        ("institution-parts='short' use-first='1'", "A"),
        ("institution-parts='short-long' use-first='1'", "A"),
    ] {
        assert_eq!(institution(attributes, COURT), expected, "{attributes}");
    }
    let both = format!("{PERSON}, {COURT}");
    let substitute = "substitute-use-first='1' use-last='1'";
    assert_eq!(institution(substitute, &both), "G P, D");
    assert_eq!(institution("", r#"{"literal": " | "}"#), "");
}

#[test]
fn joins_institutions_and_persons() {
    let (a, b) = (
        r#"{"literal": "A"}"#,
        r#"{"family": "B", "isInstitution": true}"#,
    );
    let mixed = "delimiter='; ' and='text' part-separator='/'";
    for (attributes, names, expected) in [
        (mixed, vec![a, b], "A and B"),
        (mixed, vec![PERSON, a, b], "G P; A; and B"),
        (mixed, vec![a, PERSON, PERSON], "A, G P, G P"),
        (
            "delimiter-precedes-last='never' and='text'",
            vec![a, b, a],
            "A, B and A",
        ),
    ] {
        assert_eq!(institution(attributes, &names.join(",")), expected);
    }
}

#[test]
fn east_asian_words_for_and_stand_alone() {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
        <term name='and'>與</term><term name='and' form='symbol'>、</term></terms></locale>";
    let show = |version, options| {
        let item = r#"{"id": "1", "author": [{"family": "A"}, {"family": "B"}, {"family": "C"}]}"#;
        let layout = format!("<names variable='author'><name {options}/></names>");
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, locale, item, locator, "", &layout, &limits).unwrap()
    };
    assert_eq!(show("1.1mlz1", "and='text'"), "A, B與C");
    assert_eq!(show("1.1mlz1", "and='symbol'"), "A, B、C");
    let always = "and='text' delimiter-precedes-last='always'";
    assert_eq!(show("1.1mlz1", always), "A, B, 與C");
    assert_eq!(show("1.0", "and='text'"), "A, B, 與C");
    // Signs count as well.
    let locale = &locale.replace('、', "/");
    let show = |version| {
        let item = r#"{"id": "1", "author": [{"family": "A"}, {"family": "B"}, {"family": "C"}]}"#;
        let layout = "<names variable='author'><name and='symbol'/></names>";
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, locale, item, locator, "", layout, &limits).unwrap()
    };
    assert_eq!(show("1.1mlz1"), "A, B/C");
    assert_eq!(show("1.0"), "A, B, / C");
}

#[test]
fn institutions_have_a_look_of_their_own() {
    let look = "<name prefix='['/><institution><institution-part name='long' \
                font-style='italic' prefix='('/></institution>";
    let item = format!(r#""author": [{{"literal": "A|B"}}, {PERSON}]"#);
    let layout = format!("<names variable='author'>{look}</names>");
    assert_eq!(authors(&layout, &item), "(<i>A</i>, (<i>B</i>, [G P");
    let layout = "<names variable='author'><name prefix='['/></names>";
    assert_eq!(authors(layout, &item), "[A, B, [G P");
    // The names that take the place of others keep the look.
    let layout = format!(
        "<names variable='editor'>{look}<substitute><names variable='author'/></substitute>\
         </names>"
    );
    assert_eq!(authors(&layout, &item), "(<i>A</i>, (<i>B</i>, [G P");
    let layout = "<names variable='author'><name/><institution><institution-part name='long' \
                  if-short='true' prefix='('/></institution></names>";
    assert_eq!(authors(layout, &item), "A, B, G P");
}

#[test]
fn a_text_is_the_name_of_an_institution() {
    let names = "<names variable='authority'><name/><institution use-first='1'/></names>";
    for authority in [r#""A|B""#, r#"[{"literal": "A|B"}]"#] {
        let item = format!(r#""authority": {authority}"#);
        assert_eq!(authors(names, &item), "A");
        assert_eq!(authors("<text variable='authority'/>", &item), "");
    }
    let committee = "<names variable='committee'><name/></names>";
    assert_eq!(authors(committee, r#""committee": "A|B""#), "A, B");
    let plain = r#"{"id": "1", "type": "legal_case", "authority": "A|B"}"#;
    let shown = render_item(
        plain,
        "",
        "<text variable='authority'/>",
        &Limits::default(),
    );
    assert_eq!(shown.unwrap(), "A|B");
}

#[test]
fn leaves_out_names_by_their_number() {
    let count = |attributes: &str, count: usize| {
        let layout = format!("<names variable='author'><name {attributes}/></names>");
        let names = vec![r#"{"literal": "A"}"#; count].join(",");
        !authors(&layout, &format!(r#""author": [{names}]"#)).is_empty()
    };
    assert!(count("suppress-min='3'", 2) && !count("suppress-min='3'", 3));
    assert!(!count("suppress-max='3'", 3) && count("suppress-max='3'", 4));
    assert!(count("suppress-min='0'", 1));
    assert!(!count("suppress-max='3' form='count'", 3));
    assert!(count("suppress-max='3' form='count'", 4));
    // The text belongs to the names, and nothing stands in for them.
    let layout = "<group><text value='by '/><names variable='author'>\
        <name suppress-max='1'/><substitute><text variable='title'/></substitute></names></group>";
    assert_eq!(authors(layout, r#""author": [{"literal": "A"}]"#), "");
}
