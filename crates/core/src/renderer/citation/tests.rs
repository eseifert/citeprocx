use crate::document::{Citation, Cite, Document};
use crate::error::Limits;
use crate::output::write::OutputFormat;
use crate::reference::Reference;
use crate::style::StyleFile;

const AUTHOR_YEAR: &str = "<group delimiter=', '><group delimiter=' '>\
    <names variable='author'><name form='short'/><substitute><text variable='title'/>\
    </substitute></names><date variable='issued'><date-part name='year'/></date></group>\
    <text variable='locator'/></group>";
const NUMBER: &str = "<group delimiter=' '><text variable='title'/>\
    <text variable='citation-number' prefix='[' suffix=']'/><text variable='locator'/></group>";

/// Renders a citation of the references with these ids, such as `A2000`, which
/// is a work by A from this year. More of them end in `x`. A locator may follow behind `@`.
fn citation(class: &str, options: &str, layout: &str, cites: &str) -> String {
    citation_with(class, options, layout, cites, |_| ())
}

fn citation_with(
    class: &str,
    options: &str,
    layout: &str,
    cites: &str,
    change: impl Fn(&mut [Cite]),
) -> String {
    let style = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='{class}' version='1.0'>\
         <info><title>T</title><id>i</id></info>\
         <citation {options}><layout prefix='(' suffix=')' delimiter='; '>{layout}</layout>\
         </citation></style>"
    );
    let limits = Limits::default();
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits.clone());
    let mut cites: Vec<Cite> = cites
        .split(' ')
        .map(|cite| {
            let (id, locator) = cite.split_once('@').unwrap_or((cite, ""));
            Cite {
                locator: locator.to_owned(),
                ..Cite::new(id)
            }
        })
        .collect();
    for cite in &cites {
        let (author, year) = cite.id.trim_end_matches('x').split_at(1);
        let year = if year.is_empty() { "null" } else { year };
        let author = match author {
            "-" => String::new(),
            _ => format!(r#""author": [{{"family": "{author}"}}],"#),
        };
        let json = format!(
            r#"{{"id": "{}", {author} "issued": {{"date-parts": [[{year}]]}}}}"#,
            cite.id
        );
        document.add_references(Reference::parse_all(json.as_bytes(), &limits).unwrap());
    }
    change(&mut cites);
    document.push_citation(Citation { cites, note: 0 }).unwrap();
    document.update().unwrap();
    document.citation(0).unwrap().to_owned()
}

#[test]
fn groups_cites_with_the_same_names() {
    let cites = "A2001 B2002 A2003";
    let show = |class, options| citation(class, options, AUTHOR_YEAR, cites);
    assert_eq!(show("in-text", ""), "(A 2001; B 2002; A 2003)");
    let group = "cite-group-delimiter=' + '";
    assert_eq!(show("in-text", group), "(A 2001 + A 2003; B 2002)");
    let year = "collapse='year'";
    assert_eq!(show("in-text", year), "(A 2001, 2003; B 2002)");
    // The order of notes is part of what the author says.
    assert_eq!(show("note", year), "(A 2001; B 2002; A 2003)");
    let suffix = "collapse='year-suffix' cite-group-delimiter=' + '";
    assert_eq!(show("in-text", suffix), "(A 2001 + 2003; B 2002)");
    let adjacent = "A2001 A2003 B2002";
    assert_eq!(
        citation("note", year, AUTHOR_YEAR, adjacent),
        "(A 2001; 2003; B 2002)"
    );
}

#[test]
fn groups_need_names() {
    let options = "collapse='year'";
    assert_eq!(
        citation("in-text", options, AUTHOR_YEAR, "-2001 -2002"),
        "(2001; 2002)"
    );
    // Nothing is left of the last cite, so it is not shown.
    assert_eq!(
        citation("in-text", options, AUTHOR_YEAR, "A2001 A"),
        "(A 2001)"
    );
    assert_eq!(
        citation("in-text", options, AUTHOR_YEAR, "A A2001"),
        "(A, 2001)"
    );
}

#[test]
fn delimits_collapsed_groups() {
    let options = "collapse='year' after-collapse-delimiter=' # '";
    for (cites, expected) in [
        ("A2001 A2002 B2003 C2004", "(A 2001, 2002 # B 2003; C 2004)"),
        ("A2001@5 A2002 A2003", "(A 2001, 5 # 2002, 2003)"),
    ] {
        assert_eq!(citation("in-text", options, AUTHOR_YEAR, cites), expected);
    }
}

#[test]
fn collapses_ranges_of_numbers() {
    let show = |cites, change: &dyn Fn(&mut [Cite])| {
        let options = "collapse='citation-number'";
        citation_with("in-text", options, NUMBER, cites, change)
    };
    let nothing = |_: &mut [Cite]| ();
    assert_eq!(show("A B", &nothing), "([1]; [2])");
    assert_eq!(show("A B C D", &nothing), "([1]–[4])");
    assert_eq!(show("A B C D@5", &nothing), "([1]–[3]; [4] 5)");
    assert_eq!(show("A A B C", &nothing), "([1]; [1]–[3])");
    let prefix = |cites: &mut [Cite]| cites[1].prefix = "see ".to_owned();
    assert_eq!(show("A B C D", &prefix), "([1]; see [2]–[4])");
    let suffix = |cites: &mut [Cite]| cites[2].suffix = " end".to_owned();
    assert_eq!(show("A B C D", &suffix), "([1]; [2]; [3] end; [4])");
}

#[test]
fn a_new_sentence_needs_no_delimiter() {
    let show = |suffix: &str, prefix: &str| {
        let change = |cites: &mut [Cite]| {
            cites[0].suffix = suffix.to_owned();
            cites[1].prefix = prefix.to_owned();
        };
        citation_with("note", "", NUMBER, "A B", change)
    };
    assert_eq!(show(" end.", "See "), "([1] end. See [2])");
    assert_eq!(show(" end.", "see "), "([1] end.; see [2])");
    assert_eq!(show(" ff.", ""), "([1] ff.; [2])");
    assert_eq!(show(" end", "See "), "([1] end; See [2])");
}

#[test]
fn collapses_year_suffixes() {
    let show = |collapse, cites, change: &dyn Fn(&mut [Cite])| {
        let options = format!(
            "collapse='{collapse}' disambiguate-add-year-suffix='true' \
             year-suffix-delimiter=','"
        );
        let layout = "<names variable='author' suffix=' '/><date variable='issued'>\
                      <date-part name='year'/></date>\
                      <text variable='locator' prefix=', p. '/>";
        citation_with("in-text", &options, layout, cites, change)
    };
    let nothing = |_: &mut [Cite]| ();
    let same = "A1 A1x A1xx A1xxx A1xxxx A1xxxxx A2";
    let (plain, ranged) = ("year-suffix", "year-suffix-ranged");
    assert_eq!(show(plain, same, &nothing), "(A 1a,b,c,d,e,f, 2)");
    assert_eq!(show(ranged, same, &nothing), "(A 1a–f, 2)");
    assert_eq!(show(ranged, "A1 A1x B1", &nothing), "(A 1a,b; B 1)");
    // The example of the specification.
    let locator = "A1 A1x A1xx A1xxx@5 A1xxxx A1xxxxx";
    assert_eq!(show(ranged, locator, &nothing), "(A 1a–c, 1d, p. 5, 1e,f)");
    let affixes = |cites: &mut [Cite]| {
        cites[1].prefix = "see ".to_owned();
        cites[3].suffix = " end".to_owned();
    };
    let expected = "(A 1a, see 1b,c, 1d end, 1e,f, 2)";
    assert_eq!(show(ranged, same, &affixes), expected);
}

#[test]
fn delimits_year_suffixes() {
    let show = |options: &str| {
        let options =
            format!("collapse='year-suffix' disambiguate-add-year-suffix='true' {options}");
        citation("in-text", &options, AUTHOR_YEAR, "A1 A1x")
    };
    assert_eq!(show(""), "(A 1a; b)");
    assert_eq!(show("cite-group-delimiter=', '"), "(A 1a, b)");
    let both = "cite-group-delimiter=', ' year-suffix-delimiter=','";
    assert_eq!(show(both), "(A 1a,b)");
}

#[test]
fn collapses_only_letters_behind_the_year() {
    let options = "collapse='year-suffix' disambiguate-add-year-suffix='true'";
    let show = |year: &str, suffix: &str| {
        let layout = format!("<names variable='author' suffix=' '/>{year}{suffix}");
        citation("in-text", options, &layout, "A1 A1x")
    };
    let year = "<date variable='issued'><date-part name='year'/></date>";
    let suffix = "<text variable='year-suffix'/>";
    assert_eq!(show(year, suffix), "(A 1a; b)");
    let behind = format!("{suffix}<text value='!'/>");
    assert_eq!(show(year, &behind), "(A 1a!, 1b!)");
    let hyphen = "<text variable='year-suffix' prefix='-'/>";
    assert_eq!(show("<text value='n.d.'/>", hyphen), "(A n.d.-a, n.d.-b)");
}
