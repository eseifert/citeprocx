use super::*;
use crate::error::Limits;
use crate::reference::Reference;

/// Shows the positions of cites. Each citation is a note number with the
/// letters of its references, which may be followed by a locator. Every
/// position shows the number of an earlier note with the first cite.
fn positions(citations: &[(u32, &str)]) -> String {
    let json = br#"{"id": 1}"#;
    let reference = Reference::parse_all(json, &Limits::default())
        .unwrap()
        .remove(0);
    let mut tracker = Tracker::new(3, 2);
    // Takes the short way for single cites.
    let mut other = Tracker::new(3, 2);
    let mut shown = Vec::new();
    for (note, cites) in citations {
        let cites = cites.split_whitespace().map(|cite| {
            let (source, locator) = cite.split_at(1);
            let (locator, locator_extra) = locator.split_once('|').unwrap_or((locator, ""));
            let source = u32::from(source.as_bytes()[0] - b'A');
            Cite {
                source,
                work: source,
                locator,
                locator_extra,
                ..Cite::new(&reference)
            }
        });
        let mut cites: Vec<Cite> = cites.collect();
        if let [cite] = cites[..] {
            let standing = other.assign_only(*note, Cited::new(&cite));
            tracker.assign(*note, &mut cites);
            assert_eq!(standing, cites[0].standing);
        } else {
            other.assign(*note, &mut cites.clone());
            tracker.assign(*note, &mut cites);
        }
        let cites = cites.iter().map(|cite| {
            let position = match cite.standing.position {
                Position::First => return "first".to_owned(),
                Position::Ibid => "ibid",
                Position::IbidWithLocator => "ibid+",
                _ => "later",
            };
            let near = if cite.standing.is_near { "~" } else { "" };
            format!("{position}{near}{}", cite.standing.first_note)
        });
        shown.push(cites.collect::<Vec<_>>().join(","));
    }
    shown.join(" ")
}

#[test]
fn follows_the_locators() {
    assert_eq!(
        positions(&[(1, "A A A1 A1 A2 A")]),
        "first,ibid~0,ibid+~0,ibid~0,ibid+~0,later~0"
    );
    // The same page in another version.
    assert_eq!(positions(&[(1, "A1|a A2|a A2|b")]), "first,ibid+~0,later~0");
}

#[test]
fn ibid_needs_a_single_cite_directly_before() {
    assert_eq!(positions(&[(1, "A"), (2, "A")]), "first ibid~1");
    assert_eq!(positions(&[(1, "A A"), (2, "A")]), "first,ibid~0 later~1");
    assert_eq!(positions(&[(1, "A"), (3, "A")]), "first later~1");
    // Note 1 has two citations.
    assert_eq!(
        positions(&[(1, "B"), (1, "A"), (2, "A"), (2, "A")]),
        "first first later~1 ibid~1"
    );
}

#[test]
fn near_depends_on_the_last_cite() {
    assert_eq!(
        positions(&[(1, "A"), (3, "B A"), (5, "A"), (8, "A")]),
        "first first,later~1 later~1 later1"
    );
}

#[test]
fn text_and_notes_do_not_mix() {
    assert_eq!(
        positions(&[(0, "A"), (1, "A"), (0, "A"), (2, "B"), (3, "A")]),
        "first first ibid~0 first later~1"
    );
}

#[test]
fn notes_may_start_again() {
    assert_eq!(
        positions(&[(5, "A"), (1, "B A"), (1, "A")]),
        "first first,later5 later~5"
    );
}
