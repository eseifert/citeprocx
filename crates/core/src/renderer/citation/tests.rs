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
/// is a work by A from this year. A locator may follow behind `@`.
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
        let (author, year) = cite.id.split_at(1);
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
