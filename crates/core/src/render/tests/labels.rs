//! Labels within numbers, which only CSL-M knows.

use super::*;

const LOCALE: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
    <term name='page'><single>page</single><multiple>pages</multiple></term>\
    <term name='chapter'><single>chapter</single><multiple>chapters</multiple></term>\
    <term name='chapter' form='short'><single>ch.</single><multiple>chs.</multiple></term>\
    <term name='chapter' form='symbol'>[%s]</term>\
    <term name='note' form='short'><single>n.</single><multiple>nn.</multiple></term>\
    <term name='note' form='symbol'>*</term>\
    <term name='ordinal'>th</term></terms></locale>";

/// Renders a cite of a reference that has `number` as its pages, too.
fn cite(version: &str, number: &str, layout: &str) -> Result<String> {
    let item =
        format!(r#"{{"id": "1", "type": "book", "page": "{number}", "volume": "{number}"}}"#);
    let locator = (number, Term::Chapter);
    let limits = Limits::default();
    render_cite(version, LOCALE, &item, locator, "", layout, &limits)
}

fn show(number: &str, layout: &str) -> String {
    cite("1.1mlz1", number, layout).unwrap()
}

#[test]
fn numbers_have_labels_inside() {
    let layout = "<label variable='locator' suffix=' '/><number variable='locator'/>";
    for (number, expected) in [
        ("5", "chapter 5"),
        ("5-7 n. 3", "chapters 5–7 n. 3"),
        ("5, n. 3, 4", "chapter 5, nn. 3, 4"),
        ("5 pos. 3", "chapter 5 pos. 3"),
        ("5 ch. 6", "chapters 5 6"),
        ("5(a) n. 3, 4", "chapter 5(a) n. 3, 4"),
    ] {
        assert_eq!(show(number, layout), expected, "{number}");
    }
    let ordinal = "<number variable='locator' form='ordinal'/>";
    assert_eq!(show("5-7 n. 3", ordinal), "5th–7th n. 3");
    assert_eq!(cite("1.0", "5-7 n. 3", ordinal).unwrap(), "5-7 n. 3");
}

#[test]
fn labels_inside_have_the_form_of_the_label_outside() {
    let number = "<number variable='locator'/>";
    let label = "<label variable='locator' form='symbol'/>";
    // The label can stand on either side of the number.
    assert_eq!(
        show("5 & 7 n. 3", &format!("{label}{number}")),
        "[5] &#38; [7] * 3"
    );
    assert_eq!(
        show("5 & 7 n. 3", &format!("{number}{label}")),
        "[5] &#38; [7] * 3"
    );
    assert_eq!(show("5 & 7 n. 3", number), "5 &#38; 7 n. 3");
}

#[test]
fn elements_around_a_label_change_its_form() {
    let limits = Limits::default();
    let render = |layout: &str| {
        let macros = "<macro name='m'><label variable='locator'/><number variable='locator'/></macro>\
                      <macro name='n'><text macro='m' label-form='long'/></macro>";
        let locator = ("5 n. 3", Term::Chapter);
        render_cite("1.1mlz1", LOCALE, ITEM, locator, macros, layout, &limits).unwrap()
    };
    assert_eq!(render("<text macro='m'/>"), "chapter5 n. 3");
    assert_eq!(render("<text macro='m' label-form='short'/>"), "ch.5 n. 3");
    // The outermost form wins, and it ends with its element.
    let symbol = "<text macro='n' label-form='symbol'/>";
    assert_eq!(render(symbol), "[5] * 3");
    let both = format!("{symbol}<label variable='locator'/>");
    assert_eq!(render(&both), "[5] * 3chapter");
    let number = "<number variable='locator' label-form='symbol'/>";
    assert_eq!(render(number), "5 * 3");
    let capital = "<text macro='m' label-capitalize-if-first='true'/>";
    assert_eq!(render(capital), "Chapter5 n. 3");
}

#[test]
fn pages_show_their_own_label() {
    let number = "<number variable='page'/>";
    assert_eq!(show("ch. 5-7 n. 3", number), "chs. 5–7 n. 3");
    assert_eq!(show("5-7", number), "5–7");
    // Not if the style takes care of it.
    let tested = "<choose><if page='chapter'><text value='C'/></if></choose>";
    assert_eq!(show("ch. 5", &format!("{tested}{number}")), "C5");
    // Other variables have no labels.
    assert_eq!(show("ch. 5", "<number variable='volume'/>"), "ch. 5");
}

#[test]
fn a_volume_is_always_a_volume() {
    let number = "<number variable='volume'/>";
    let numeric = "<choose><if is-numeric='volume'><text value='!'/></if></choose>";
    for (volume, expected) in [
        ("vol. 5", "5!"),
        ("vol. 5 n. 3, 4", "5 nn. 3, 4!"),
        ("ch. 5", "ch. 5"),
    ] {
        assert_eq!(show(volume, &format!("{number}{numeric}")), expected);
    }
    assert_eq!(cite("1.0", "vol. 5", number).unwrap(), "5");
}

#[test]
fn texts_that_are_no_numbers_have_markup() {
    let number = "<number variable='volume'/>";
    for (volume, expected) in [
        ("<i>a</i> 1 - 6", "<i>a</i> 1-6"),
        ("<i>5</i>", "<i>5</i>"),
        ("5 - 6", "5–6"),
    ] {
        assert_eq!(show(volume, number), expected);
    }
    // Without the extensions, a digit at the start is enough for a number.
    let show = |volume| cite("1.0", volume, number).unwrap();
    assert_eq!(show("<i>a</i> 1 - 6"), "<i>a</i> 1 - 6");
    assert_eq!(show("1<i>a</i>"), "1&#60;i&#62;a&#60;/i&#62;");
}

#[test]
fn a_label_can_stand_around_any_number() {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
        <term name='edition'> %s edn.</term><term name='volume'>[%s]</term></terms></locale>";
    let item = r#"{"id": "1", "edition": "2-3", "volume": "2-3"}"#;
    let limits = Limits::default();
    let show = |version, layout: &str| {
        let locator = ("", Term::Page);
        render_cite(version, locale, item, locator, "", layout, &limits).unwrap()
    };
    let [edition, volume] = ["edition", "volume"].map(|name| {
        let number = format!("<number variable='{name}'/>");
        // It does not matter whether there is a label.
        for label in ["", &format!("<label variable='{name}'/>")] {
            let shown = show("1.1mlz1", &format!("{label}{number}"));
            assert_eq!(shown, show("1.1mlz1", &number), "{name}");
        }
        number
    });
    assert_eq!(show("1.1mlz1", &volume), "[2]–[3]");
    assert_eq!(show("1.1mlz1", &edition), " 2–3 edn.");
    assert_eq!(show("1.0", &edition), "2–3");
    // `cs:text` shows the edition alone.
    assert_eq!(show("1.1mlz1", "<text variable='edition'/>"), "2-3");
}

#[test]
fn a_number_can_be_cut() {
    for (volume, start, expected) in [
        ("12345", "-3", "’345"),
        ("12", "-3", "’12"),
        ("１２３４", "-3", "’２３４"),
        ("12345", "3", "’45"),
        ("12345", "0", "’12345"),
        ("12", "2", ""),
        ("No. 123", "3", "’123"),
        ("12", "-32768", "’12"),
    ] {
        let number = format!("<number variable='volume' substring='{start}' prefix='’'/>");
        assert_eq!(show(volume, &number), expected, "{volume} {start}");
    }
}

#[test]
fn a_locator_appears_once() {
    let twice = "<number variable='locator'/><text variable='locator'/>";
    assert_eq!(show("5", twice), "5");
    assert_eq!(cite("1.0", "5", twice).unwrap(), "5");
}

#[test]
fn many_labels_take_little_time() {
    let layout = "<label variable='locator'/><number variable='locator'/>".repeat(3);
    let start = std::time::Instant::now();
    for label in ["n. 1 ", "n. ", "x. 1 ", "ch. 1 ", "a", "1-", ". "] {
        // Reaching a limit is fine as well.
        let result = cite("1.1mlz1", &label.repeat(100_000), &layout);
        assert!(result.is_ok() || result.is_err_and(|e| e.kind() == ErrorKind::Limit));
    }
    assert!(start.elapsed().as_secs() < 20);
}

#[test]
fn a_static_label_keeps_its_form() {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
        <term name='chapter' form='short'>ch.</term>\
        <term name='chapter' form='static'>[%s]</term></terms></locale>";
    let limits = Limits::default();
    let layout = "<group label-form='short'><label variable='locator' form='static'/>\
                  <number variable='locator'/></group>";
    let locator = ("5", Term::Chapter);
    let item = r#"{"id": "1", "type": "book"}"#;
    let text = render_cite("1.1mlz1", locale, item, locator, "", layout, &limits);
    assert_eq!(text.unwrap(), "[5]");
}

#[test]
fn docket_numbers_are_no_ranges() {
    let layout = "<number variable='number'/>";
    for (item_type, expected) in [("legal_case", "12-345"), ("report", "12–345")] {
        let item = format!(r#"{{"id": "1", "type": "{item_type}", "number": "12-345"}}"#);
        for version in ["1.0", "1.1mlz1"] {
            let locator = ("", Term::Page);
            let limits = Limits::default();
            let text = render_cite(version, LOCALE, &item, locator, "", layout, &limits);
            assert_eq!(text.unwrap(), expected);
        }
    }
}

#[test]
fn a_number_can_have_a_gender() {
    let locale = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='fr-FR'><terms>\
        <term name='ordinal'>e</term>\
        <term name='ordinal-01' gender-form='masculine' match='whole-number'>er</term>\
        <term name='ordinal-01' gender-form='feminine' match='whole-number'>re</term>\
        <term name='volume' gender='masculine'>volume</term></terms></locale>";
    let layout = "<number variable='volume' form='ordinal'/>\
        <number variable='volume' form='ordinal' gender='feminine'/>\
        <number variable='volume' form='ordinal'/>";
    let item = r#"{"id": "1", "type": "book", "volume": "1"}"#;
    for (version, expected) in [("1.1mlz1", "1er1re1er"), ("1.0", "1er1er1er")] {
        let (locator, limits) = (("", Term::Page), Limits::default());
        let text = render_cite(version, locale, item, locator, "", layout, &limits);
        assert_eq!(text.unwrap(), expected);
    }
}
