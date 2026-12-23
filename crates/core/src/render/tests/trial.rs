//! Groups that are only shown if their output passes a test.

use super::*;

const LOCALE: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
    <term name='page'>p.</term><term name='section'>§</term><term name='note'>[%s]</term>\
    <term name='book'>第</term></terms></locale>";

const ITEM: &str = r#"{"id": "1", "type": "book", "volume": "8", "title": "T <sup>2</sup>"}"#;

fn show(label: Term, layout: &str) -> String {
    let limits = Limits::default();
    let locator = ("5", label);
    render_cite("1.1mlz1", LOCALE, ITEM, locator, "", layout, &limits).unwrap()
}

/// Which of these labels let a group with a test appear behind some element.
fn passes(test: &str, before: &str) -> String {
    let labels = [
        ("none", Term::Chapter),
        ("word", Term::Page),
        ("symbol", Term::Section),
        ("around", Term::Note),
        ("cjk", Term::Book),
    ];
    let layout = format!(
        "{before}<group prefix='~' require='{test}'><label variable='locator'/>\
         <number variable='locator'/></group>"
    );
    let shown = labels
        .iter()
        .filter(|(_, term)| show(*term, &layout).contains('~'));
    shown.map(|(name, _)| *name).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_comma_depends_on_both_sides() {
    let number = "<text value='1'/>";
    let word = "<text value='a'/>";
    assert_eq!(passes("comma-safe", number), "none word");
    assert_eq!(passes("comma-safe", word), "word");
    assert_eq!(passes("comma-safe-numbers-only", number), "none");
    assert_eq!(passes("comma-safe-numbers-only", word), "");
    assert_eq!(passes("empty-label", word), "none");
    assert_eq!(passes("empty-label-no-decor", word), "none around");
}

#[test]
fn knows_what_ends_with_a_number() {
    for (before, expected) in [
        ("", false),
        ("<number variable='volume'/>", true),
        ("<number variable='volume' form='roman'/>", true),
        ("<number variable='volume' suffix=')'/>", false),
        ("<number variable='volume' prefix='('/>", true),
        ("<text value='a' suffix='1'/>", false),
        ("<text value='1' font-weight='bold'/>", true),
        ("<text value='1' vertical-align='sup'/>", false),
        ("<text variable='title'/>", false),
        (
            "<group vertical-align='sup'><text value='1'/></group>",
            false,
        ),
        (
            "<text value='1'/><group><text variable='URL'/></group>",
            true,
        ),
        (
            "<text value='1'/><group reject='empty-label'><number variable='volume'/></group>",
            true,
        ),
    ] {
        let shown = passes("comma-safe-numbers-only", before);
        assert_eq!(!shown.is_empty(), expected, "{before}");
    }
    // Groups that have no text yet do not separate it from the number.
    let nested = "<text value='1'/><group delimiter=' '><group prefix='(' require='comma-safe'>\
                  <number variable='locator'/></group></group>";
    assert_eq!(show(Term::Page, nested), "1(5");
}

#[test]
fn opposite_tests_see_the_same_text() {
    let content = "<number variable='volume'/></group>";
    let layout = format!(
        "<text value='a'/><group reject='comma-safe'>{content}\
         <group require='comma-safe' prefix=','>{content}"
    );
    assert_eq!(show(Term::Page, &layout), "a8");
}

#[test]
fn a_removed_group_leaves_no_trace() {
    // The locator can still be shown, although CSL-M shows it only once.
    let layout = "<group reject='empty-label'><number variable='locator'/></group>\
                  <group require='empty-label'><number variable='locator'/></group>";
    assert_eq!(show(Term::Page, layout), "5");
    // For the group around it, it is like an empty variable.
    let failed = "<group reject='empty-label'><number variable='locator'/></group>";
    let layout = format!("<group><text value='a'/>{failed}</group>");
    assert_eq!(show(Term::Page, &layout), "");
    let layout = format!("<group delimiter='-'>{failed}<number variable='volume'/></group>");
    assert_eq!(show(Term::Page, &layout), "8");
}
