//! Titles in CSL-M.

use super::*;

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
