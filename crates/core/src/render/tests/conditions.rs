//! The conditions that only CSL-M knows.

use super::*;

const COURTS: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'>\
    <court-class name='high' country='fi' courts='hao kho'/>\
    <court-class name='low' country='fi' courts='ho'/></locale>";

/// Whether the content of a branch with these conditions is shown.
fn holds(item: &str, conditions: &str) -> bool {
    let item = format!(r#"{{"id": "1", "type": "legal_case", {item}}}"#);
    let layout = format!("<choose>{conditions}<text value='x'/></if></choose>");
    let locator = ("", Term::Page);
    let limits = Limits::default();
    let shown = render_cite("1.1mlz1", COURTS, &item, locator, "", &layout, &limits);
    !shown.unwrap().is_empty()
}

#[test]
fn tests_what_csl_m_adds() {
    let item = r#""jurisdiction": "fi:helsinki", "authority": "kho", "genre": "email",
        "issued": {"date-parts": [[2000, 5]]}, "accessed": {"date-parts": [[2000, 5, 3]]},
        "submitted": {"date-parts": [[2000]]}, "event-date": {"literal": "x"},
        "author": [{"literal": "A|B"}], "number": "ch. 5", "volume": "5 6", "page": "7""#;
    for (condition, expected) in [
        ("country='fi'", true),
        ("country='fi:helsinki'", false),
        ("jurisdiction='fi:helsinki'", true),
        ("jurisdiction='fi'", false),
        ("variable='country'", true),
        ("court-class='high'", true),
        ("court-class='low'", false),
        ("court-class='low high' match='any'", true),
        ("variable='court-class'", true),
        ("genre='email'", true),
        ("genre='podcast'", false),
        ("has-day='accessed'", true),
        ("has-day='issued'", false),
        ("has-to-month-or-season='issued'", true),
        ("has-to-month-or-season='accessed'", false),
        ("has-year-only='submitted'", true),
        ("has-year-only='event-date'", false),
        ("has-subunit='author'", true),
        ("has-subunit='authority'", false),
        ("number='chapter'", true),
        ("page='page'", true),
        ("is-multiple='volume'", true),
        // The label does not count.
        ("is-multiple='number'", false),
        ("context='citation'", true),
        ("context='bibliography'", false),
        ("variable='volume edition' match='nand'", true),
        ("variable='volume number' match='nand'", false),
    ] {
        assert_eq!(
            holds(item, &format!("<if {condition}>")),
            expected,
            "{condition}"
        );
    }
    // A case without a jurisdiction is American.
    for condition in ["country='us'", "jurisdiction='us'", "variable='country'"] {
        assert!(holds(r#""title": "T""#, &format!("<if {condition}>")));
    }
    assert!(!holds(r#""jurisdiction": "de""#, "<if country='us'>"));
}

#[test]
fn combines_nested_conditions() {
    let (yes, no) = (
        "<condition variable='title'/>",
        "<condition variable='volume'/>",
    );
    for (rule, both, mixed, neither) in [
        ("all", true, false, false),
        ("any", true, true, false),
        ("none", false, false, true),
        ("nand", false, true, true),
    ] {
        let holds = |a, b| {
            let conditions = format!("<if><conditions match='{rule}'>{a}{b}</conditions>");
            holds(r#""title": "T""#, &conditions)
        };
        assert_eq!(holds(yes, yes), both, "{rule}");
        assert_eq!(holds(yes, no), mixed, "{rule}");
        assert_eq!(holds(no, no), neither, "{rule}");
    }
}

#[test]
fn a_jurisdiction_is_only_shown_behind_its_country() {
    let layout = "<group delimiter=' '><text value='x'/><text variable='country' form='short'/>\
        <text variable='jurisdiction' form='short'/></group>";
    let show = |version: &str, jurisdiction: &str, layout: &str| {
        let item = format!(r#"{{"id": "1", "jurisdiction": "{jurisdiction}"}}"#);
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, LOCALE, &item, locator, "", layout, &limits).unwrap()
    };
    assert_eq!(show("1.1mlz1", "us", layout), "x us");
    assert_eq!(show("1.1mlz1", "us:ny", layout), "x us us:ny");
    let long = "<text variable='jurisdiction'/>";
    assert_eq!(show("1.1mlz1", "us", long), "us");
    let short = "<text variable='jurisdiction' form='short'/>";
    assert_eq!(show("1.0", "us", short), "us");
    let group = "<group><text value='x'/><text variable='jurisdiction' form='short'/></group>";
    assert_eq!(show("1.1mlz1", "us", group), "x");
    assert_eq!(show("1.1mlz1", "", group), "");
}
