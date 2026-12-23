//! CSL-M: several publishers with a place for each of them.

use super::*;

const LOCALE: &str =
    "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms/></locale>";

#[test]
fn publishers_stand_together_with_their_places() {
    let render = |version: &str, attributes: &str, publisher: &str, place: &str| {
        let item =
            format!(r#"{{"id": "1", "publisher": "{publisher}", "publisher-place": "{place}"}}"#);
        let layout = format!(
            "<group delimiter=': ' {attributes}><text variable='publisher-place'/>\
                 <text variable='publisher' font-style='italic'/></group>"
        );
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, LOCALE, &item, locator, "", &layout, &limits).unwrap()
    };
    let show = |attributes: &str, publisher, place| {
        let attributes = format!("subgroup-delimiter=', ' {attributes}");
        render("1.1mlz1", &attributes, publisher, place)
    };
    assert_eq!(show("", "A; B", "X;Y"), "X: <i>A</i>, Y: <i>B</i>");
    assert_eq!(show("", "A; ; C", "X; Y; Z"), "X: <i>A</i>, Y, Z: <i>C</i>");
    // Without a place for each publisher the texts stay as they are.
    assert_eq!(show("", "A; B", "X"), "X: <i>A; B</i>");
    assert_eq!(show("", "A", "X"), "X: <i>A</i>");
    assert_eq!(show("", "A; B", ""), "<i>A; B</i>");
    let and = "and='symbol'";
    assert_eq!(show(and, "A; B", "X; Y"), "X: <i>A</i> &#38; Y: <i>B</i>");
    let always = "and='symbol' subgroup-delimiter-precedes-last='always' prefix='('";
    assert_eq!(
        show(always, "A; B", "X; Y"),
        "(X: <i>A</i>, &#38; Y: <i>B</i>"
    );
    assert_eq!(render("1.1mlz1", "", "A; B", "X; Y"), "X; Y: <i>A; B</i>");
    let plain = render("1.0", "subgroup-delimiter=', '", "A; B", "X; Y");
    assert_eq!(plain, "X; Y: <i>A; B</i>");
}
