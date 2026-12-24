//! CSL-M: dates with the eras of Japan, ranges of years, and repeated years.

use super::*;

const LOCALE: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='ja-JP'>\
     <date form='text'><date-part name='year' suffix='年'/><date-part name='month' \
     form='numeric' suffix='月'/><date-part name='day' suffix='日'/></date></locale>";

fn show(issued: &str, date: &str) -> String {
    let item = format!(r#"{{"id": "1", "issued": {{"date-parts": [{issued}]}}}}"#);
    let (locator, limits) = (("", Term::Page), Limits::default());
    render_cite("1.1mlz1", LOCALE, &item, locator, "", date, &limits).unwrap()
}

#[test]
fn counts_the_years_of_an_era() {
    let date = "<date variable='issued' form='imperial'/>";
    for (issued, expected) in [
        ("[1868, 9, 7]", "1868年9月7日"),
        ("[1873, 1, 1]", "明治6年1月1日"),
        ("[1912, 7, 29]", "明治45年7月29日"),
        ("[1912, 7, 30]", "大正1年7月30日"),
        ("[1926, 12, 25]", "昭和1年12月25日"),
        ("[1983, 10]", "昭和58年10月"),
        ("[1989, 1, 7]", "昭和64年1月7日"),
        ("[1989, 1, 8]", "平成1年1月8日"),
        ("[2019, 4, 30]", "平成31年4月30日"),
        ("[2019, 5, 1]", "令和1年5月1日"),
        ("[1988, 10, 7], [1990, 1, 2]", "昭和63年10月7–平成2年1月2日"),
    ] {
        assert_eq!(show(issued, date), expected);
    }
}

#[test]
fn texts_get_no_affixes_from_the_locale() {
    let item = r#"{"id": "1", "issued": {"literal": "近刊"}}"#;
    let date = "<date variable='issued' form='text'/>";
    let (locator, limits) = (("", Term::Page), Limits::default());
    let text = render_cite("1.0", LOCALE, item, locator, "", date, &limits);
    assert_eq!(text.unwrap(), "近刊");
}

#[test]
fn the_form_can_belong_to_the_year() {
    let year = "<date variable='issued'><date-part name='year' form='imperial'/></date>";
    assert_eq!(show("[1983, 10, 7]", year), "昭和58");
}

#[test]
fn ranges_of_years_have_a_format() {
    let show = |attribute: &str, issued: &str, parts: &str| {
        let item = format!(r#"{{"id": "1", "issued": {{"date-parts": [{issued}]}}}}"#);
        let version = format!("1.1mlz1' {attribute} default-locale='en-US");
        let date = format!("<date variable='issued'>{parts}</date>");
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(&version, LOCALE, &item, locator, "", &date, &limits).unwrap()
    };
    let year = "<date-part name='year' suffix='.'/>";
    let short = "<date-part name='year' form='short'/>";
    let month = "<date-part name='month' form='numeric' suffix='/'/><date-part name='year'/>";
    for (format, issued, parts, expected) in [
        ("expanded", "[1978], [1983]", year, "1978–1983."),
        ("minimal", "[1978], [1983]", year, "1978–83."),
        ("minimal", "[1998], [2003]", year, "1998–2003."),
        ("minimal", "[1901], [1902]", year, "1901–2."),
        ("minimal-two", "[1901], [1902]", year, "1901–02."),
        ("chicago", "[1900], [1902]", year, "1900–1902."),
        ("minimal", "[1978], [1983]", short, "78–83"),
        ("minimal", "[1978, 3], [1983, 4]", month, "3/1978–4/1983"),
        ("minimal", "[1983]", year, "1983."),
    ] {
        let attribute = format!("year-range-format='{format}'");
        assert_eq!(
            show(&attribute, issued, parts),
            expected,
            "{format} {issued}"
        );
    }
    assert_eq!(show("", "[1978], [1983]", year), "1978–1983.");
}

#[test]
fn the_year_of_a_volume_is_not_repeated() {
    let year = "<date variable='issued'><date-part name='year'/></date>";
    let layout = format!(
        "<number variable='collection-number' prefix='[' suffix=']'/><text variable='volume'/>\
         <group prefix=' (' suffix=')' delimiter=' '><text variable='authority'/>{year}</group>"
    );
    let show = |version: &str, fields: &str| {
        let item = format!(r#"{{"id": "1", "volume": "2", {fields}}}"#);
        let (locator, limits) = (("", Term::Page), Limits::default());
        render_cite(version, LOCALE, &item, locator, "", &layout, &limits).unwrap()
    };
    let case = r#""type": "legal_case", "jurisdiction": "ca:on", "collection-number": "1999","#;
    let of_1999 = format!(r#"{case} "issued": {{"date-parts": [[1999, 5, 1]]}}"#);
    let range = format!(r#"{case} "issued": {{"date-parts": [[1999], [2001]]}}"#);
    let disabled = "1.1mlz1' disable-duplicate-year-suppression='us ca";
    for (version, fields, expected) in [
        ("1.1mlz1", of_1999.clone(), "[1999]2"),
        (
            "1.1mlz1",
            of_1999.replace("[[1999", "[[2000"),
            "[1999]2 (2000)",
        ),
        (
            "1.1mlz1",
            of_1999.replace("legal_case", "bill"),
            "[1999]2 (1999)",
        ),
        ("1.1mlz1", range, "[1999]2 (1999–2001)"),
        ("1.0", of_1999.clone(), "[1999]2 (1999)"),
        (disabled, of_1999, "[1999]2 (1999)"),
    ] {
        assert_eq!(show(version, &fields), expected, "{version} {fields}");
    }
}
