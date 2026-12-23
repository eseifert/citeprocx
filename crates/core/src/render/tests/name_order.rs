//! Names whose language has an order of its own.

use super::*;

/// Renders the author Musashi Miyamoto, whose name has more JSON.
fn author(version: &str, name: &str, language: &str, options: &str) -> String {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'>\
        <style-options name-as-sort-order='hu ja' name-never-short='ja'/></locale>";
    let item = format!(
        r#"{{"id": "1", "type": "book", "language": "{language}",
            "author": [{{"family": "Miyamoto", "given": "Musashi" {name}}}, {{"family": "B"}}]}}"#
    );
    let layout = format!("<names variable='author'><name {options}/></names>");
    let (locator, limits) = (("", Term::Page), Limits::default());
    render_cite(version, locale, &item, locator, "", &layout, &limits).unwrap()
}

#[test]
fn the_language_of_a_name_decides_about_its_order() {
    let ja = r#", "multi": {"main": "ja-Latn"}"#;
    let en = r#", "multi": {"main": "en"}"#;
    for (name, language, expected) in [
        ("", "", "Musashi Miyamoto, B"),
        ("", "de", "Musashi Miyamoto, B"),
        ("", "ja", "Miyamoto Musashi, B"),
        ("", "hu-HU", "Miyamoto Musashi, B"),
        ("", "en<ja", "Miyamoto Musashi, B"),
        (ja, "", "Miyamoto Musashi, B"),
        (en, "ja", "Musashi Miyamoto, B"),
    ] {
        assert_eq!(author("1.1mlz1", name, language, ""), expected);
        assert_eq!(author("1.0", name, language, ""), "Musashi Miyamoto, B");
    }
}

#[test]
fn some_names_have_no_short_form() {
    let show = |language, options| author("1.1mlz1", "", language, options);
    assert_eq!(show("ja", "form='short'"), "Miyamoto Musashi, B");
    assert_eq!(show("hu", "form='short'"), "Miyamoto, B");
    assert_eq!(
        show("ja", "name-as-sort-order='all'"),
        "Miyamoto Musashi, B"
    );
    let initials = "initialize-with='.'";
    assert_eq!(show("ja", initials), "Miyamoto M., B");
}

#[test]
fn a_static_name_keeps_its_particle() {
    let name = r#", "static-ordering": true, "non-dropping-particle": "no""#;
    let initials = "initialize-with='.'";
    assert_eq!(author("1.0", name, "", initials), "no Miyamoto M., B");
}

#[test]
fn a_single_given_name_looks_like_one() {
    let layout = "<names variable='author'><name><name-part name='family' \
                  text-case='uppercase'/></name></names>";
    let item = r#"{"id": "1", "type": "book", "author": [{"given": "Prince"}, {"family": "Doe"}]}"#;
    let text = render_item(item, "", layout, &Limits::default());
    assert_eq!(text.unwrap(), "Prince, DOE");
}

#[test]
fn an_element_can_require_that_editors_are_translators() {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
        <term name='editor'>ed</term><term name='translator'>tr</term>\
        <term name='editortranslator'>ed+tr</term></terms></locale>";
    let names = |variables: &str, inner: &str| {
        format!("<names variable='{variables}'{inner}<label prefix=' '/></names>")
    };
    let editor = "<names variable='editor'/><names variable='translator'/>";
    let first = names("translator editor", " require-match='true'>");
    let first = first.replace(
        "</names>",
        &format!("<substitute>{editor}</substitute></names>"),
    );
    let second = names("editor translator", ">");
    let layout = format!("<group delimiter='. '>{first}{second}</group>");
    let render = |locale: &str, item: &str| {
        let item = format!(r#"{{"id": "1", {item}}}"#);
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite("1.1mlz1", locale, &item, locator, "", &layout, &limits).unwrap()
    };
    let (a, b) = (r#"[{"family": "A"}]"#, r#"[{"family": "B"}]"#);
    for (item, expected) in [
        (format!(r#""editor": {a}, "translator": {a}"#), "A ed+tr"),
        (format!(r#""editor": {a}, "translator": {b}"#), "A ed. B tr"),
        (format!(r#""translator": {b}"#), "B tr"),
        (r#""title": "T""#.to_owned(), ""),
    ] {
        assert_eq!(render(locale, &item), expected, "{item}");
    }
    // Without the term the attribute has no effect.
    let without = locale.replace("editortranslator", "author");
    let item = format!(r#""editor": {a}, "translator": {b}"#);
    assert_eq!(render(&without, &item), "B trA ed. A edB tr");
}
