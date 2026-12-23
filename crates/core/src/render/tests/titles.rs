//! Titles in CSL-M.

use super::*;

#[test]
fn legal_references_have_capitals_of_their_own() {
    let show = |version, more| {
        let item = format!(r#"{{"id": "1", "title": "the case of a cat", {more}}}"#);
        let layout = "<text variable='title' text-case='title'/>";
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, LOCALE, &item, locator, "", layout, &limits).unwrap()
    };
    let changed = "The Case of a Cat";
    for (more, expected) in [
        (r#""type": "book""#, changed),
        (r#""type": "legal_case""#, "the case of a cat"),
        (
            r#""type": "book", "jurisdiction": "gb""#,
            "the case of a cat",
        ),
    ] {
        assert_eq!(show("1.1mlz1", more), expected);
        assert_eq!(show("1.0", more), changed);
    }
}

const TITLE: &str =
    r#"{"id": "1", "type": "book", "title": "The cat : a dog", "title-short": "The cat"}"#;

fn title(version: &str, layout: &str) -> String {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'>\
                  <style-options leading-noise-words='a,an,the'/></locale>";
    let limits = Limits::default();
    render_cite(
        version,
        locale,
        TITLE,
        ("", Term::Page),
        "",
        layout,
        &limits,
    )
    .unwrap()
}

#[test]
fn shows_parts_of_a_title() {
    let layout = "<group delimiter='|'><text variable='title'/>\
        <text variable='title' form='short'/><text variable='title-main'/>\
        <text variable='title-sub'/></group>";
    assert_eq!(
        title("1.1mlz1", layout),
        "The cat: a dog|The cat|The cat|a dog"
    );
    assert_eq!(title("1.0", layout), "The cat : a dog|The cat");
    let test = "<choose><if variable='title-sub'><text value='yes'/></if></choose>";
    assert_eq!(title("1.1mlz1", test), "yes");
}

#[test]
fn moves_articles_out_of_the_way() {
    let layout = "<group delimiter='|'><text variable='title' leading-noise-words='demote'/>\
        <text variable='title' leading-noise-words='drop' text-case='capitalize-first'/>\
        <text variable='title' leading-noise-words='demote' form='short'/></group>";
    let expected = "cat: a dog, The|Cat: a dog|cat, The";
    assert_eq!(title("1.1mlz1", layout), expected);
}
