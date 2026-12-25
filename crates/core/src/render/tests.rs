mod abbreviations;
mod conditions;
mod dates;
mod institutions;
mod labels;
mod name_order;
mod subgroup;
mod titles;
mod trial;

use super::*;
use crate::error::ErrorKind;
use crate::output::write::{OutputFormat, Scratch, write};
use crate::style::StyleFile;

const LOCALE: &str = "<locale xmlns='http://purl.org/net/xbiblio/csl' xml:lang='en-US'><terms>\
    <term name='open-quote'>“</term><term name='close-quote'>”</term>\
    <term name='open-inner-quote'>‘</term><term name='close-inner-quote'>’</term>\
    <term name='edition' form='short'>ed.</term>\
    <term name='and'>and</term><term name='and' form='symbol'>+</term>\
    <term name='page'><single>page</single><multiple>pages</multiple></term>\
    <term name='number-of-pages'><single>page</single><multiple>pages</multiple></term>\
    <term name='month-03'>March</term><term name='month-03' form='short'>Mar.</term>\
    <term name='month-04'>April</term><term name='season-02'>Summer</term>\
    <term name='bc'> BC</term><term name='ad'> AD</term>\
    <term name='et-al'>et al.</term><term name='editor'><single>editor</single>\
    <multiple>editors</multiple></term><term name='editortranslator'>both</term>\
    <term name='ordinal'>th</term><term name='ordinal-03'>rd</term>\
    <term name='long-ordinal-03'>third</term></terms>\
    <date form='text'><date-part name='month' suffix=' '/><date-part name='day' suffix=', '/>\
    <date-part name='year'/></date></locale>";

const ITEM: &str = r#"{"id": "1", "type": "book", "title": "On <i>A.</i>",
    "title-short": "A", "volume": "3", "page": "12-15", "number-of-pages": 200, "number": "3,4 & 27",
    "edition": "2-a", "locator": "x", "publisher": "P",
    "URL": "http://a.b/c'd\"<i>e</i>",
    "author": [{"family": "Doe"}, {"family": "Roe"}],
    "issued": {"raw": "2000?"}}"#;

fn try_render(macros: &str, layout: &str, limits: &Limits) -> Result<String> {
    render_item(ITEM, macros, layout, limits)
}

fn render_item(item: &str, macros: &str, layout: &str, limits: &Limits) -> Result<String> {
    render_in(LOCALE, item, macros, layout, limits)
}

fn render_in(
    locale: &str,
    item: &str,
    macros: &str,
    layout: &str,
    limits: &Limits,
) -> Result<String> {
    render_cite(
        "1.0",
        locale,
        item,
        ("", Term::Page),
        macros,
        layout,
        limits,
    )
}

fn render_cite(
    version: &str,
    locale: &str,
    item: &str,
    (locator, label): (&str, Term),
    macros: &str,
    layout: &str,
    limits: &Limits,
) -> Result<String> {
    let style = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='{version}'>\
         <info><title>T</title><id>i</id></info>{macros}\
         <citation><layout>{layout}</layout></citation></style>"
    );
    let StyleFile::Independent(style) = StyleFile::parse(style.as_bytes(), limits)? else {
        panic!("dependent");
    };
    let locale = Locale::parse(locale.as_bytes(), limits)?;
    let lang = locale.lang().and_then(Lang::parse).unwrap_or_default();
    let merge = |lang: &Lang| Locale::merge(lang, std::slice::from_ref(&locale), &[]);
    let setup = Setup::new(&style, &lang, merge, limits.clone());
    let references = Reference::parse_all(item.as_bytes(), limits)?;
    let item = Item {
        standing: Some(Standing::FIRST),
        locator,
        label,
        ..Item::new(&references[0])
    };
    let mut out = Buffer::default();
    let nodes = style.citation.layouts[0].nodes.clone();
    render(&setup, &item, nodes, &mut Memory::default(), &mut out)?;
    let mut html = String::new();
    let quotes = |_| &setup.main.quotes;
    let mut scratch = Scratch::default();
    write(&out, quotes, OutputFormat::Html, &mut scratch, &mut html);
    Ok(html)
}

fn show(macros: &str, layout: &str) -> String {
    try_render(macros, layout, &Limits::default()).unwrap()
}

#[test]
fn renders_text() {
    assert_eq!(
        show(
            "",
            "<text variable='title' prefix='(' suffix=')' quotes='true'/>\
             <text variable='title' form='short' text-case='lowercase'/>\
             <text variable='scale' prefix='-'/><text value=' x '/>\
             <text term='edition' form='short' strip-periods='true'/>\
             <text variable='page-first' prefix=' '/>"
        ),
        "(“On <i>A.</i>”)a x ed 12"
    );
}

#[test]
fn renders_numbers_and_labels() {
    for (layout, expected) in [
        ("<text variable='page'/>", "12–15"),
        ("<text variable='edition'/>", "2-a"),
        ("<number variable='number'/>", "3, 4 + 27"),
        (
            "<number variable='number' form='ordinal'/>",
            "3rd, 4th + 27th",
        ),
        (
            "<number variable='number' form='long-ordinal'/>",
            "third, 4th + 27th",
        ),
        (
            "<number variable='number' form='roman' text-case='uppercase'/>",
            "III, IV + XXVII",
        ),
        ("<label variable='page'/>", "pages"),
        ("<label variable='page' plural='never'/>", "page"),
        ("<label variable='number-of-pages'/>", "pages"),
        ("<label variable='locator'/>", ""),
        (
            "<group><label variable='page'/><text variable='scale'/></group>",
            "",
        ),
    ] {
        assert_eq!(show("", layout), expected, "{layout}");
    }
}

/// Renders the date of issue, given as JSON.
fn date(issued: &str, layout: &str) -> String {
    let item = format!(r#"{{"id": "1", "issued": {issued}}}"#);
    render_item(&item, "", layout, &Limits::default()).unwrap()
}

#[test]
fn narrows_spaces_at_french_marks() {
    for (text, expected) in [
        ("a : b « c » !", "a_: b «_c_»_!"),
        ("a: b (c ;)", "a: b (c_;)"),
        ("« ", "«_"),
        ("ab", "ab"),
        ("a  b   c", "a~ b~  c"),
        ("  ", "~ "),
        ("a </span> b", "a~</span> b"),
        ("a <span class=\"nocase\"> b", "a~<span class=\"nocase\"> b"),
        ("«  a  ; b", "«~ a~ ; b"),
    ] {
        assert_eq!(
            with_set_spaces(text)
                .replace('\u{202f}', "_")
                .replace('\u{a0}', "~"),
            expected
        );
    }
}

#[test]
fn splits_dates_off_locators() {
    for (extra, year, text) in [
        ("2010-12-01", Some(2010), ""),
        ("2010-12-01 a b", Some(2010), "a b"),
        ("2010-12-01, a", Some(2010), "a"),
        (" 2010-12-01", None, "2010-12-01"),
        ("2010-12", None, "2010-12"),
        ("2010-13-01", None, "2010-13-01"),
        ("2010-1-1", None, "2010-1-1"),
        ("2010-12-ü1", None, "2010-12-ü1"),
        ("", None, ""),
    ] {
        let (date, rest) = split_date(extra);
        assert_eq!((date.map(|d| d.start.year), rest), (year, text), "{extra}");
    }
}

#[test]
fn renders_localized_dates() {
    let text = "<date variable='issued' form='text'/>";
    for (issued, expected) in [
        ("[2000, 3, 5]", "March 5, 2000"),
        ("[2000, 3]", "March 2000"),
        ("[2000, 3, 5], [2000, 3, 8]", "March 5–8, 2000"),
        ("[2000, 3, 5], [2000, 4, 8]", "March 5–April 8, 2000"),
        ("[2000, 3, 5], [2001, 3, 5]", "March 5, 2000–March 5, 2001"),
        ("[2000, 3], [2000, 3]", "March 2000"),
        ("[2000], [0]", "2000–"),
        ("[2000, 14]", "Summer 2000"),
        ("[-44, 3]", "March 44 BC"),
        ("[79]", "79 AD"),
        ("[50], [79]", "50–79 AD"),
        ("[990], [1010]", "990–1010"),
        ("[-100, 3], [-90, 4]", "March 100–April 90 BC"),
        ("[-50], [79]", "50 BC–79 AD"),
        ("[-50], [0]", "50 BC–"),
    ] {
        let issued = format!(r#"{{"date-parts": [{issued}]}}"#);
        assert_eq!(date(&issued, text), expected, "{issued}");
    }
    assert_eq!(
        date(r#"{"literal": "in <i>spring</i>"}"#, text),
        "in <i>spring</i>"
    );
    let changed = "<date variable='issued' form='text' date-parts='year-month' prefix='('>\
        <date-part name='month' form='short' strip-periods='true' font-style='italic'/></date>";
    let range = r#"{"date-parts": [[2000, 3, 5], [2000, 3, 8]]}"#;
    assert_eq!(date(range, changed), "(<i>Mar</i> 2000");
    let without_year = "<date variable='issued' form='text' date-parts='month-day'/>";
    assert_eq!(date(range, without_year), "March 5–8");
    let to_year = r#"{"date-parts": [[2000, 3], [2001]]}"#;
    assert_eq!(date(to_year, without_year), "March ");
    assert_eq!(date(to_year, text), "March 2000–2001");
}

#[test]
fn renders_dates_of_the_style() {
    let own = "<date variable='issued' delimiter='/'>\
        <date-part name='year' form='short' range-delimiter=' to '/>\
        <date-part name='month' form='numeric-leading-zeros'/>\
        <date-part name='day' form='ordinal' range-delimiter='-'/></date>";
    for (issued, expected) in [
        ("[2009, 3, 5]", "09/03/5th"),
        ("[2009, 3, 5], [2009, 3, 8]", "09/03/5th-8th"),
        ("[2009, 3, 5], [2009, 4, 8]", "09/03/5th–04/8th"),
        ("[2009, 3], [2010]", "09/03 to 10"),
    ] {
        let issued = format!(r#"{{"date-parts": [{issued}]}}"#);
        assert_eq!(date(&issued, own), expected, "{issued}");
    }
    let only_day =
        "<group><text value='on '/><date variable='issued'><date-part name='day'/></date></group>";
    assert_eq!(date(r#"{"date-parts": [[2009, 3]]}"#, only_day), "");
}

#[test]
fn renders_the_name_of_a_season_in_the_place_of_the_month() {
    let text = "<date variable='issued' form='text'/>";
    let year = "<date variable='issued' form='text' date-parts='year'/>";
    let own = "<date variable='issued'>\
        <date-part name='month' form='numeric' text-case='uppercase' suffix='/'/>\
        <date-part name='year'/></date>";
    let spring = r#"{"date-parts": [[2019]], "season": "spring <i>a</i>"}"#;
    assert_eq!(date(spring, text), "spring <i>a</i> 2019");
    assert_eq!(date(spring, year), "2019");
    assert_eq!(date(spring, own), "SPRING <i>A</i>/2019");
    let range = r#"{"date-parts": [[2019], [2020]], "season": "Spring"}"#;
    assert_eq!(date(range, text), "Spring 2019–2020");
    let month = "<date variable='issued'><date-part name='month'/></date>";
    assert_eq!(date(spring, &format!("<group>{month}</group>")), "");
    let both = format!("<group>{year}{month}</group>");
    assert_eq!(date(spring, &both), "2019spring <i>a</i>");
}

#[test]
fn renders_a_text_in_the_place_of_the_year() {
    let soon = r#"{"literal": "<i>soon</i>"}"#;
    let year = "<date variable='issued'>\
        <date-part name='year' prefix='(' suffix=')' font-weight='bold'/></date>";
    assert_eq!(date(soon, year), "(<b><i>soon</i></b>)");
    // Styles such as APA write the year and the day separately.
    let day = "<date variable='issued' form='text' date-parts='month-day' prefix=', '/>";
    let own = "<date variable='issued'><date-part name='month'/></date>";
    assert_eq!(
        date(soon, &format!("<group>{year}{day}{own}</group>")),
        "(<b><i>soon</i></b>)"
    );
    assert_eq!(date(soon, day), "");
}

/// Renders names. Each is given as family name, given name and suffix.
fn names(fields: &[(&str, &[[&str; 3]])], layout: &str) -> String {
    let mut item = String::from(r#"{"id": "1", "title": "T""#);
    for (variable, names) in fields {
        let name = |[family, given, suffix]: &[&str; 3]| {
            format!(r#"{{"family": "{family}", "given": "{given}", "suffix": "{suffix}"}}"#)
        };
        let names: Vec<String> = names.iter().map(name).collect();
        item += &format!(r#", "{variable}": [{}]"#, names.join(","));
    }
    render_item(&(item + "}"), "", layout, &Limits::default()).unwrap()
}

const JO: [&str; 3] = ["Doe", "Jo Ann", ""];
const VAN: [&str; 3] = ["van Gogh", "Vincent", "III"];
const XI: [&str; 3] = ["Roe", "Xi", ""];
const MAO: [&str; 3] = ["毛", "泽东", ""];

#[test]
fn renders_lists_of_names() {
    let list = [JO, VAN, XI, MAO];
    for (count, options, expected) in [
        (1, "and='text'", "Jo Ann Doe"),
        (2, "", "Jo Ann Doe, Vincent van Gogh III"),
        (2, "and='text' form='short'", "Doe and van Gogh"),
        (3, "and='symbol' form='short'", "Doe, van Gogh, + Roe"),
        (
            3,
            "and='text' form='short' delimiter-precedes-last='never'",
            "Doe, van Gogh and Roe",
        ),
        (
            2,
            "and='text' form='short' delimiter-precedes-last='always'",
            "Doe, and van Gogh",
        ),
        (
            2,
            "initialize-with='. ' name-as-sort-order='all'",
            "Doe, J. A., Gogh, V. van, III",
        ),
        (
            4,
            "name-as-sort-order='all'",
            "Doe, Jo Ann, Gogh, Vincent van, III, Roe, Xi, 毛泽东",
        ),
        (
            3,
            "form='short' et-al-min='3' et-al-use-first='1'",
            "Doe et al.",
        ),
        (
            3,
            "form='short' et-al-min='3' et-al-use-first='2'",
            "Doe, van Gogh, et al.",
        ),
        (
            4,
            "form='short' et-al-min='3' et-al-use-first='2' et-al-use-last='true'",
            "Doe, van Gogh, … 毛",
        ),
        (4, "form='count'", "4"),
        (4, "form='count' et-al-min='3' et-al-use-first='1'", "1"),
    ] {
        let layout = format!("<names variable='author'><name {options}/></names>");
        let shown = names(&[("author", &list[..count])], &layout);
        assert_eq!(shown, expected, "{options}");
    }
}

#[test]
fn formats_parts_of_names() {
    let parts = "<name-part name='family' text-case='uppercase' prefix='{' suffix='}'/>\
                 <name-part name='given' font-style='italic' prefix='(' suffix=')'/>";
    let own = format!("<names variable='author'><name>{parts}</name></names>");
    let inverted = own.replace("<name>", "<name name-as-sort-order='all'>");
    let author: [(&str, &[[&str; 3]]); 1] = [("author", &[VAN])];
    assert_eq!(names(&author, &own), "(<i>Vincent</i>) {VAN GOGH III}");
    assert_eq!(
        names(&author, &inverted),
        "{GOGH}, (<i>Vincent</i> VAN), III"
    );
    // The look of `cs:name` is that of each name.
    let each = "<names variable='author'><name form='short' and='text' font-weight='bold' prefix='[' \
                suffix=']' et-al-min='3' et-al-use-first='2' delimiter-precedes-et-al='never'/></names>";
    let shown = |list| names(&[("author", list)], each);
    assert_eq!(shown(&[JO, XI]), "[<b>Doe</b>] and [<b>Roe</b>]");
    assert_eq!(shown(&[JO, XI, VAN]), "[<b>Doe</b>], [<b>Roe</b>] et al.");
}

#[test]
fn binds_particles_to_the_name_in_some_languages() {
    let item = r#"{"id": "1", "author": [{"family": "van Gogh", "given": "Vincent de",
        "suffix": "III"}]}"#;
    let french = LOCALE.replace("en-US", "fr-CA");
    for (options, expected) in [
        ("", "Vincent de~van~Gogh III"),
        ("form='short'", "van~Gogh"),
        ("name-as-sort-order='all'", "Gogh, Vincent de van, III"),
    ] {
        let layout = format!("<names variable='author'><name {options}/></names>");
        let shown = |locale| render_in(locale, item, "", &layout, &Limits::default()).unwrap();
        assert_eq!(shown(&french), expected.replace('~', "\u{a0}"), "{options}");
        assert_eq!(shown(LOCALE), expected.replace('~', " "), "{options}");
    }
}

#[test]
fn suffixes_have_periods_like_initials() {
    let author: [(&str, &[[&str; 3]]); 1] = [("author", &[["Doe", "Jo", "Jr."]])];
    for (options, expected) in [
        ("", "Jo Doe Jr."),
        ("initialize-with='.'", "J. Doe Jr."),
        ("initialize-with=''", "J Doe Jr"),
        ("initialize-with='' initialize='false'", "Jo Doe Jr"),
        ("initialize-with='' name-as-sort-order='all'", "Doe, J, Jr"),
    ] {
        let layout = format!("<names variable='author'><name {options}/></names>");
        assert_eq!(names(&author, &layout), expected, "{options}");
    }
}

#[test]
fn labels_names() {
    let layout = "<names variable='editor translator' delimiter='; ' prefix='[' suffix=']'>\
                  <name form='short'/><label prefix=' (' suffix=')'/></names>";
    for (editor, translator, expected) in [
        (&[JO, XI][..], &[][..], "[Doe, Roe (editors)]"),
        (&[JO], &[JO], "[Doe (both)]"),
        (&[JO], &[XI], "[Doe (editor); Roe]"),
        (&[], &[], ""),
    ] {
        let fields = [("editor", editor), ("translator", translator)];
        assert_eq!(names(&fields, layout), expected);
    }
}

#[test]
fn substitutes_empty_names() {
    let layout = "<names variable='author' prefix='[' suffix=']'><name form='short'/><label prefix=', '/>\
         <substitute><names variable='editor'/><text variable='title'/></substitute></names>\
         <names variable='editor' prefix=' by '/><text variable='title' prefix='. '/>";
    assert_eq!(names(&[("editor", &[JO])], layout), "[Doe, editor]. T");
    assert_eq!(names(&[], layout), "T");
    let fields: [(&str, &[[&str; 3]]); 2] = [("author", &[XI]), ("editor", &[JO])];
    assert_eq!(names(&fields, layout), "[Roe] by Jo Ann Doe. T");
}

#[test]
fn the_first_substitute_can_stand_in_a_branch() {
    let editors = "<names variable='editor'/><names variable='translator'/>";
    let layout = |inner: &str| {
        format!(
            "<names variable='author'><name form='short'/><substitute><choose>\
             <if type='map'/><else>{inner}</else></choose></substitute></names>"
        )
    };
    let fields: [(&str, &[[&str; 3]]); 2] = [("editor", &[JO]), ("translator", &[XI])];
    assert_eq!(names(&fields, &layout(editors)), "Doe");
    assert_eq!(names(&fields[1..], &layout(editors)), "Roe");
    let group = format!("<group delimiter=', '>{editors}</group>");
    assert_eq!(names(&fields, &layout(&group)), "Doe, Roe");
}

#[test]
fn short_substitutes_look_like_the_names_they_replace() {
    let around = |substitute: &str| {
        let layout = format!(
            "<names variable='author' font-weight='bold' prefix='[' suffix=']'><name and='text'/>\
             <label prefix=' '/><substitute>{substitute}</substitute></names>"
        );
        let macros = "<macro name='m'><names variable='editor'/></macro>";
        let item = r#"{"id": 1, "editor": [{"family": "Doe"}, {"family": "Roe"}]}"#;
        render_item(item, macros, &layout, &Limits::default()).unwrap()
    };
    let editor = "<names variable='editor'/>";
    let same = "[<b>Doe and Roe editors</b>]";
    assert_eq!(around(editor), same);
    let choose = format!("<choose><if type='book'/><else>{editor}</else></choose>");
    assert_eq!(around(&choose), same);
    let group = format!("<group prefix='('>{editor}</group>");
    assert_eq!(around(&group), format!("({same}"));
    // These have a look of their own.
    let own = "<names variable='editor'><name/></names>";
    assert_eq!(around(own), "Doe, Roe");
    assert_eq!(around("<text macro='m'/>"), "Doe, Roe");
}

#[test]
fn addresses_stay_as_they_are() {
    assert_eq!(
        show("", "<text variable='URL'/>"),
        "http://a.b/c'd\"&#60;i&#62;e&#60;/i&#62;"
    );
}

#[test]
fn sets_delimiters_between_what_is_there() {
    let choose = "<choose><if variable='scale'><text value='no'/></if>\
                  <else><text value='b'/><text variable='scale'/><text value='c'/></else></choose>";
    let group = format!(
        "<group delimiter=', ' prefix='[' suffix=']'>{choose}<text variable='volume'/>\
         <group><text variable='scale'/></group><text macro='m'/></group>"
    );
    let macros = "<macro name='m'><text value='d'/><text value='e'/></macro>";
    assert_eq!(show(macros, &group), "[b, c, 3, de]");
}

#[test]
fn leaves_out_groups_without_values() {
    let empty = "<text value='a'/><text variable='scale'/>";
    for (macros, layout, expected) in [
        ("", format!("<group prefix='('>{empty}</group>"), ""),
        ("", empty.to_owned(), "a"),
        (
            "",
            "<group><text value='b'/><text variable='year-suffix'/></group>".to_owned(),
            "b",
        ),
        (empty, "<text macro='m'/>".to_owned(), ""),
        (empty, "<group><text value='b'/><text macro='m'/></group>".to_owned(), ""),
        (
            "<text value='a'/>",
            "<group><text macro='m'/><text variable='scale'/></group>".to_owned(),
            "a",
        ),
        (
            "",
            "<group><text value='a'/><choose><if type='book'><text variable='scale'/></if></choose></group>"
                .to_owned(),
            "",
        ),
    ] {
        let macros = format!("<macro name='m'>{macros}</macro>");
        assert_eq!(show(&macros, &layout), expected, "{layout}");
    }
}

#[test]
fn decides_conditions() {
    for (condition, expected) in [
        ("type='book'", true),
        ("type='book map'", true),
        ("type='book map' variable='scale'", false),
        ("type='chapter map'", false),
        ("type='book map' match='any'", true),
        ("type='map' match='none'", true),
        ("variable='title scale' match='none'", false),
        ("variable='author issued page-first'", true),
        ("variable='locator'", false),
        ("is-numeric='volume'", true),
        ("is-numeric='publisher'", false),
        ("is-uncertain-date='issued'", true),
        ("position='first'", true),
        ("position='ibid'", false),
        ("disambiguate='true'", false),
    ] {
        let layout = format!(
            "<choose><if {condition}><text value='y'/></if><else><text value='n'/></else></choose>"
        );
        let expected = if expected { "y" } else { "n" };
        assert_eq!(show("", &layout), expected, "{condition}");
    }
}

#[test]
fn limits_work_and_size() {
    // Every macro calls the next one twice, which gives 2^40 elements.
    let mut macros = String::from("<macro name='m0'><text value='abc'/></macro>");
    for i in 1..=40 {
        let call = format!("<text macro='m{}'/>", i - 1);
        macros += &format!("<macro name='m{i}'>{call}{call}</macro>");
    }
    let limited = |limits: &Limits| {
        let error = try_render(&macros, "<text macro='m40'/>", limits).unwrap_err();
        assert_eq!((error.kind(), error.offset()), (ErrorKind::Limit, None));
        error.to_string()
    };
    let limits = Limits::default();
    assert_eq!(limited(&limits), "one cite needs more than 100000 steps");
    let limits = Limits {
        output_bytes: 1000,
        ..limits
    };
    assert_eq!(limited(&limits), "more than 1000 bytes of output");
}

#[test]
fn limits_long_lists_of_names() {
    let author = vec![r#"{"family": "a"}"#; 9000].join(",");
    let item = format!(r#"{{"id": "1", "author": [{author}]}}"#);
    let delimiter = "-".repeat(9000);
    let layout = format!("<names variable='author'><name delimiter='{delimiter}'/></names>");
    let error = render_item(&item, "", &layout, &Limits::default()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Limit);
}

#[test]
fn keeps_periods_of_addresses_and_numbers() {
    let item = r#"{"id": "1", "title": "A. b. 5. c.", "URL": "https://x.org/a.b",
        "section": "s. 50.1", "publisher": "P. Q."}"#;
    let inner = "<text variable='title'/>|<text variable='URL' font-style='italic'/>|\
        <text variable='section' prefix='p. '/><text variable='publisher' quotes='true'/>";
    let inner = inner.replace('|', "<text value=' '/>");
    let limits = Limits::default();
    let layout = format!("<group strip-periods='true'>{inner}</group>");
    let shown = render_item(item, "", &layout, &limits).unwrap();
    assert_eq!(shown, "A b 5 c <i>https://x.org/a.b</i> p s 50.1“P Q”");
}

#[test]
fn reading_a_long_text_is_work() {
    let limits = Limits {
        render_steps: 2_000,
        ..Limits::default()
    };
    // Each element reads 100 steps of text and shows little or nothing of it.
    let long = "1, ".repeat(100 * BYTES_PER_STEP / 3 + 1);
    let item = format!(r#"{{"id": "1", "page": "{long}", "volume": "{long}"}}"#);
    for element in [
        "<choose><if is-numeric='volume'><text value=''/></if></choose>",
        "<choose><if variable='page-first'><text value=''/></if></choose>",
        "<label variable='volume'/>",
        "<text variable='page-first'/>",
        "<number variable='page-first'/>",
    ] {
        let render = |count: usize| render_item(&item, "", &element.repeat(count), &limits);
        assert!(render(3).is_ok(), "{element}");
        let error = render(30).expect_err(element);
        assert_eq!(error.message(), "one cite needs more than 2000 steps");
    }
}
