use super::{MOST_FORMS, MOST_UNUSED};
use crate::document::{Citation, Cite, Document};
use crate::error::Limits;
use crate::output::write::OutputFormat;
use crate::reference::Reference;
use crate::style::{Style, StyleFile};

const SUFFIX: &str = "disambiguate-add-year-suffix='true'";
const YEAR: &str = "<date variable='issued'><date-part name='year'/></date>";
const AUTHOR: &str = "<names variable='author'><name form='short'/></names>";

fn style(options: &str, citation: &str, bibliography: &str) -> Box<Style> {
    style_with(options, citation, bibliography, "")
}

fn style_with(options: &str, citation: &str, bibliography: &str, macros: &str) -> Box<Style> {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='in-text' version='1.0'>\
         <info><title>T</title><id>i</id></info>{macros}\
         <citation {options}><layout delimiter='; '>{citation}</layout></citation>\
         <bibliography>{bibliography}</bibliography></style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()) {
        Ok(StyleFile::Independent(style)) => style,
        other => panic!("{other:?}"),
    }
}

/// Makes a reference from its id, title, names and year. The names look like
/// `Doe J.; Roe R.`.
fn reference(id: usize, line: &str) -> Reference {
    let mut parts = line.split(" | ");
    let mut next = || parts.next().unwrap();
    let title = next();
    let names: Vec<String> = next()
        .split("; ")
        .map(|name| {
            let (family, given) = name.split_once(' ').unwrap_or((name, ""));
            format!(r#"{{"family": "{family}", "given": "{given}"}}"#)
        })
        .collect();
    let json = format!(
        r#"{{"id": {id}, "title": "{title}", "author": [{}], "year-suffix": "x",
             "accessed": {{"date-parts": [[{}]]}}, "issued": {{"date-parts": [[{}]]}}}}"#,
        names.join(","),
        1000 + id,
        next(),
    );
    let references = Reference::parse_all(json.as_bytes(), &Limits::default());
    references.unwrap().remove(0)
}

fn document<'a>(style: &'a Style, references: &[&str]) -> Document<'a> {
    let mut document = open(style, references, Limits::default());
    document.update().unwrap();
    document
}

fn open<'a>(style: &'a Style, references: &[&str], limits: Limits) -> Document<'a> {
    let format = OutputFormat::Plain;
    let mut document = Document::new(style, None, &[], format, limits);
    for (id, line) in references.iter().enumerate() {
        document.add_references([reference(id, line)]);
        let cites = vec![Cite::new(id.to_string())];
        document.push_citation(Citation { cites, note: 0 }).unwrap();
    }
    document
}

fn citations(document: &Document) -> Vec<String> {
    let all = (0..document.citation_count()).map(|i| document.citation(i));
    all.map(|text| text.unwrap().to_owned()).collect()
}

fn entries(document: &Document) -> Vec<String> {
    document.bibliography().map(|e| e.text.to_owned()).collect()
}

#[test]
fn year_suffixes_follow_the_bibliography() {
    let sort = format!(
        "<sort><key variable='title'/></sort><layout>\
         <text variable='title'/> {YEAR}</layout>"
    );
    let style = style(SUFFIX, &format!("{AUTHOR}{YEAR}"), &sort);
    let mut document = document(
        &style,
        &[
            "C | A | 2000",
            "B | A | 2000",
            "D | A | 2001",
            "A | A | 2000",
        ],
    );
    assert_eq!(
        citations(&document),
        ["A2000c", "A2000b", "A2001", "A2000a"]
    );
    assert_eq!(entries(&document), ["A2000a", "B2000b", "C2000c", "D2001"]);

    // The letters change as soon as one of the references is gone.
    document.remove_citation(3).unwrap();
    let changes = document.update().unwrap();
    assert_eq!(citations(&document), ["A2000b", "A2000a", "A2001"]);
    assert_eq!(changes.citations, [0, 1]);
}

#[test]
fn an_element_for_the_suffix_replaces_the_default_place() {
    let references = ["A | A | 2000", "B | A | 2000"];
    let citation = format!("{YEAR}<text variable='year-suffix' prefix='-'/>");
    let style = style(SUFFIX, &citation, &format!("<layout>{YEAR}</layout>"));
    let document = document(&style, &references);
    assert_eq!(citations(&document), ["2000-a", "2000-b"]);
    assert_eq!(entries(&document), ["2000", "2000"]);
}

#[test]
fn the_date_of_a_visit_does_not_count() {
    let visit = "<date variable='accessed' suffix=' '><date-part name='year'/></date>";
    let style = style(SUFFIX, &format!("{visit}{YEAR}"), "<layout/>");
    let document = document(&style, &["A | A | 2000", "B | A | 2000"]);
    assert_eq!(citations(&document), ["1000 2000a", "1001 2000b"]);
}

#[test]
fn suffixes_need_the_option() {
    let citation = format!("{YEAR}<text variable='year-suffix'/>");
    let style = style("", &citation, "<layout/>");
    let document = document(&style, &["A | A | 2000", "B | A | 2000"]);
    assert_eq!(citations(&document), ["2000", "2000"]);
}

const NAMES: &str = "disambiguate-add-names='true' et-al-min='3' et-al-use-first='1'";
const GIVEN: &str = "disambiguate-add-givenname='true'";
const INITIALS: &str = "<names variable='author'><name form='short' initialize-with='.'/></names>";

/// Renders cites of references with these names, all of the same year.
fn cites(options: &str, citation: &str, names: &[&str]) -> Vec<String> {
    let style = style(options, citation, "<layout/>");
    let lines: Vec<String> = names.iter().map(|n| format!("T | {n} | 1")).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    citations(&document(&style, &lines))
}

#[test]
fn adds_only_names_that_help() {
    // There is no locale here, so nothing stands for "et al.".
    let names = [
        "A; B; C; D",
        "A; B; C; D",
        "A; B; E; D",
        "A; F; C; D",
        "G; B; C",
    ];
    assert_eq!(
        cites(NAMES, AUTHOR, &names),
        ["A, B, C", "A, B, C", "A, B, E", "A, F", "G"]
    );
    assert_eq!(
        cites("et-al-min='3' et-al-use-first='1'", AUTHOR, &names)[0],
        "A"
    );
    // The first cite ends where the second one goes on.
    let names = ["A; B; C", "A; B; C; D"];
    assert_eq!(cites(NAMES, AUTHOR, &names), ["A, B, C", "A, B, C, D"]);
}

#[test]
fn expands_given_names_step_by_step() {
    let names = ["Doe Ann", "Doe Al", "Doe Bob", "Roe Ann"];
    assert_eq!(
        cites(GIVEN, INITIALS, &names),
        ["Ann Doe", "Al Doe", "B. Doe", "Roe"]
    );
    assert_eq!(
        cites(GIVEN, AUTHOR, &names),
        ["Ann Doe", "Al Doe", "Bob Doe", "Roe"]
    );
    assert_eq!(
        cites(GIVEN, INITIALS, &["Doe Ann K", "Doe Al K"]),
        ["Ann K Doe", "Al K Doe"]
    );
    let limited = format!("{GIVEN} givenname-disambiguation-rule='by-cite'");
    let same = ["Doe Ann", "Doe Ann"];
    assert_eq!(cites(&limited, INITIALS, &same), ["Doe", "Doe"]);
    let rule = format!("{GIVEN} givenname-disambiguation-rule='primary-name'");
    let second = ["Doe; Roe Ann", "Doe; Roe Bob"];
    assert_eq!(cites(&rule, INITIALS, &second), ["Doe, Roe", "Doe, Roe"]);
    assert_eq!(
        cites(GIVEN, INITIALS, &second),
        ["Doe, A. Roe", "Doe, B. Roe"]
    );
}

#[test]
fn expands_added_names() {
    let options = format!("{NAMES} {GIVEN}");
    let names = ["A; B; Doe Ann", "A; B; Doe Bob"];
    assert_eq!(
        cites(&options, INITIALS, &names),
        ["A, B, A. Doe", "A, B, B. Doe"]
    );
}

#[test]
fn entries_show_what_the_cites_show() {
    let options = format!("{NAMES} {GIVEN}");
    let entry = "<layout><names variable='author'>\
                 <name initialize-with='.' et-al-min='3' et-al-use-first='1'/></names></layout>";
    let style = style(&options, INITIALS, entry);
    let document = document(&style, &["T | A; Doe Ann; B | 1", "T | A; Doe Al; B | 1"]);
    assert_eq!(entries(&document), ["A, Ann Doe", "A, Al Doe"]);
}

#[test]
fn counts_the_work() {
    let style = style(NAMES, AUTHOR, "<layout/>");
    let lines = ["T | A; B; C | 1", "T | A; D; C | 1"];
    let limits = Limits {
        disambiguation_steps: 5,
        average_disambiguation_steps: 0,
        ..Limits::default()
    };
    let error = open(&style, &lines, limits).update().unwrap_err();
    assert!(error.message().contains("more than 5 steps"), "{error}");
}

#[test]
fn the_limit_grows_with_the_document() {
    let style = style(NAMES, AUTHOR, "<layout/>");
    let limits = Limits {
        disambiguation_steps: 0,
        average_disambiguation_steps: 40,
        ..Limits::default()
    };
    for count in [1, 20, 200] {
        let pair = |i| [format!("T | A{i}; B; C | 1"), format!("T | A{i}; D; C | 1")];
        let lines: Vec<String> = (0..count).flat_map(pair).collect();
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        open(&style, &lines, limits.clone()).update().unwrap();
    }
    // The same number of references, but they are harder to tell apart.
    let alike = |i| format!("T | A; {}D{i}; C | 1", "B; ".repeat(40));
    let lines: Vec<String> = (0..40).map(alike).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let error = open(&style, &lines, limits).update().unwrap_err();
    assert!(error.message().contains("more than 1600 steps"), "{error}");
}

#[test]
fn some_rules_tell_all_names_apart() {
    let show = |rule: &str, names: &[&str]| {
        let options = format!("{GIVEN} givenname-disambiguation-rule='{rule}'");
        let citation = format!("{INITIALS}<text variable='title' prefix=' '/>");
        let style = style(&options, &citation, "<layout/>");
        let lines = names.iter().enumerate();
        let lines: Vec<String> = lines.map(|(i, n)| format!("{i} | {n} | 1")).collect();
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        citations(&document(&style, &lines)).join("; ")
    };
    let names = [
        "Doe Ann",
        "Doe Al",
        "Doe Bob; Roe Al",
        "Foe; Roe Cy",
        "Roe A.B.",
        "Roe A. B.",
    ];
    let all = "Ann Doe 0; Al Doe 1; B. Doe, A. Roe 2; Foe, C. Roe 3; A.B. Roe 4; A.B. Roe 5";
    assert_eq!(show("all-names", &names), all);
    let initials = "Doe 0; Doe 1; B. Doe, A. Roe 2; Foe, C. Roe 3; A.B. Roe 4; A.B. Roe 5";
    assert_eq!(show("all-names-with-initials", &names), initials);
    let primary = "Ann Doe 0; Al Doe 1; B. Doe, Roe 2; Foe, Roe 3; Roe 4; Roe 5";
    assert_eq!(show("primary-name", &names), primary);
    let primary = "Doe 0; Doe 1; B. Doe, Roe 2; Foe, Roe 3; Roe 4; Roe 5";
    assert_eq!(show("primary-name-with-initials", &names), primary);
    assert_eq!(show("by-cite", &names[..2]), "Doe 0; Doe 1");
}

#[test]
fn added_names_are_told_apart_as_well() {
    let options = format!("{NAMES} {GIVEN} givenname-disambiguation-rule='all-names'");
    // Hidden names do not count, but some of them have to be shown.
    let names = ["A; Doe Ann; C", "A; Foe; C", "Doe Bob", "B; Doe Cy; C"];
    assert_eq!(
        cites(&options, INITIALS, &names),
        ["A, A. Doe", "A, Foe", "B. Doe", "B"]
    );
}

#[test]
fn conditions_are_the_next_way_out() {
    let condition =
        |content: &str| format!("<choose><if disambiguate='true'>{content}</if></choose>");
    let title = condition("<text variable='title' prefix=' '/>");
    let given = condition("<names variable='author' prefix=' '/>");
    let citation = format!("{AUTHOR}{title}{given}");
    let entry = format!("<layout>{AUTHOR}{given}</layout>");
    let show = |options: &str, lines: &[&str]| {
        let style = style(options, &citation, &entry);
        let document = document(&style, lines);
        (
            citations(&document).join("; "),
            entries(&document).join("; "),
        )
    };
    let lines = [
        "S | Doe A | 1",
        "T | Doe B | 1",
        "T | Doe C | 1",
        "T | Roe D | 1",
    ];
    // Titles come first. The last one needs neither a title nor a given name.
    let (cites, entries) = show("", &lines);
    assert_eq!(cites, "Doe S; Doe T B Doe; Doe T C Doe; Roe");
    assert_eq!(entries, "Doe A Doe; Doe B Doe; Doe C Doe; Roe");
    // Names that are shown anyway are expanded before.
    assert_eq!(show(GIVEN, &lines).0, "A Doe; B Doe; C Doe; Roe");
    // Conditions that make no difference stay false.
    let same = ["T | Doe A | 1", "T | Doe A | 1"];
    assert_eq!(show("", &same).0, "Doe; Doe");
}

#[test]
fn conditions_within_others_are_tried_too() {
    let within = |content: &str| {
        format!(
            "<choose><if disambiguate='true' match='none'/><else>{content}</else></choose>\
             <choose><if disambiguate='true'><text value='!'/></if></choose>"
        )
    };
    let title = "<text variable='title' prefix=' '/>";
    let nested = within(&format!(
        "<choose><if disambiguate='true'>{title}</if></choose>"
    ));
    let show = |content: &str, lines: &[&str]| {
        let citation = format!("{AUTHOR}{content}");
        let style = style("", &citation, "<layout><text variable='title'/></layout>");
        citations(&document(&style, lines)).join("; ")
    };
    let lines = ["S | Doe A | 1", "T | Doe A | 1"];
    assert_eq!(show(&nested, &lines), "Doe S; Doe T");
    assert_eq!(show(&within(&nested), &lines), "Doe S; Doe T");
    let same = ["T | Doe A | 1", "T | Doe A | 1"];
    assert_eq!(show(&within(&nested), &same), "Doe; Doe");
}

#[test]
fn numbers_of_notes_tell_cites_apart() {
    let title = "<choose><if disambiguate='true'><text variable='title' prefix=' '/></if></choose>";
    let number = "<text variable='first-reference-note-number' prefix=' '/>";
    let style = style("", &format!("{AUTHOR}{title}{number}"), "<layout/>");
    let lines = ["S | Doe A | 1", "T | Doe B | 1"];
    let mut document = open(&style, &lines, Limits::default());
    let mut show = |notes: [u32; 4]| {
        for (index, (note, id)) in notes.into_iter().zip(["0", "1", "0", "1"]).enumerate() {
            let citation = Citation {
                cites: vec![Cite::new(id)],
                note,
            };
            if index < document.citation_count() {
                document.replace_citation(index, citation).unwrap();
            } else {
                document.push_citation(citation).unwrap();
            }
        }
        document.update().unwrap();
        citations(&document)[2..].join("; ")
    };
    assert_eq!(show([1, 2, 3, 4]), "Doe 1; Doe 2");
    // Both stand in the same note, and then in none.
    assert_eq!(show([1, 1, 3, 4]), "Doe S 1; Doe T 1");
    assert_eq!(show([0; 4]), "Doe S; Doe T");
    assert_eq!(show([1, 2, 3, 4]), "Doe 1; Doe 2");
}

#[test]
fn first_cites_can_introduce_a_name() {
    let test = |value: &str, content: &str| {
        format!("<choose><if disambiguate='{value}'>{content}</if></choose>")
    };
    let title = test("true", "<text variable='title' prefix=' '/>");
    let name = test("check-ambiguity-and-backreference", "<text value=' [x]'/>");
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>\
         <info><title>T</title><id>i</id></info><citation><layout><choose>\
         <if position='first'>first{name}{title}</if><else>{AUTHOR}{title}</else>\
         </choose></layout></citation></style>"
    );
    let xml = xml.replace("first<", "<text value='first'/><");
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &Limits::default())
    else {
        panic!("the style is invalid");
    };
    let mut document = document(&style, &["S | Doe A | 1", "T | Doe B | 1", "U | Roe | 1"]);
    assert_eq!(citations(&document), ["first S", "first T", "first"]);
    for id in ["0", "2"] {
        let cites = vec![Cite::new(id)];
        document.push_citation(Citation { cites, note: 0 }).unwrap();
    }
    // Only the first one is ambiguous and cited again.
    document.update().unwrap();
    assert_eq!(
        citations(&document),
        ["first [x] S", "first T", "first", "Doe S", "Roe"]
    );
    document.remove_citation(3).unwrap();
    document.update().unwrap();
    assert_eq!(citations(&document)[0], "first S");
}

#[test]
fn labels_get_a_suffix() {
    let label = "<text variable='citation-label'/>";
    let entry = format!("<sort><key variable='citation-label'/></sort><layout>{label}</layout>");
    let style = style(SUFFIX, &format!("{label} {YEAR}"), &entry);
    let lines = ["B | Doe | 1999", "A | Doe | 1999", "C | Aalto | 2001"];
    let document = document(&style, &lines);
    assert_eq!(
        citations(&document),
        ["Doe99a1999", "Doe99b1999", "Aalt012001"]
    );
    assert_eq!(entries(&document), ["Aalt01", "Doe99a", "Doe99b"]);
}

#[test]
fn keeps_what_did_not_change() {
    let options = format!("{NAMES} {GIVEN} givenname-disambiguation-rule='all-names'");
    let citation = format!("{INITIALS}{YEAR}");
    let style = style(&options, &citation, "<layout/>");
    let lines = [
        "T | A; B; Doe Ann | 1",
        "T | A; B; Doe Bob | 1",
        "T | Doe Cy | 1",
    ];
    let mut document = document(&style, &lines);
    let expected = ["A, B, A. Doe1", "A, B, B. Doe1", "C. Doe1"];
    assert_eq!(citations(&document), expected);

    let mut update = |line: &str, id: usize| {
        document.add_references([reference(id, line)]);
        document.set_uncited(["3"]).unwrap();
        document.renderer.count = 0;
        document.update().unwrap();
        (document.renderer.count, citations(&document))
    };
    // The short form of the new reference and its entry.
    assert_eq!(
        update("T | X | 1", 3),
        (2, expected.map(str::to_owned).to_vec())
    );
    // Now there are two persons for "C. Doe", and both cites change.
    let (count, texts) = update("T | Doe Cid | 1", 3);
    assert_eq!(texts[2], "Cy Doe1");
    // The short form, two expanded forms, a citation and two entries.
    assert_eq!(count, 6);
}

#[test]
fn edited_documents_have_the_same_limit() {
    let options = format!("{NAMES} {GIVEN} givenname-disambiguation-rule='all-names'");
    let style = style(&options, INITIALS, "<layout/>");
    let lines = [
        "T | A; B; Doe Ann | 1",
        "T | A; B; Doe Bob | 1",
        "T | Doe Cy | 1",
    ];
    let limits = |steps| Limits {
        disambiguation_steps: steps,
        average_disambiguation_steps: 0,
        ..Limits::default()
    };
    let works = |steps: &usize| open(&style, &lines, limits(*steps)).update().is_ok();
    let least = (1..10_000).find(works).unwrap();
    for (steps, is_enough) in [(least, true), (least - 1, false)] {
        let mut document = open(&style, &lines, limits(steps));
        // The last citation comes in a second update.
        let last = document.remove_citation(2).unwrap();
        document.update().unwrap();
        document.push_citation(last).unwrap();
        assert_eq!(document.update().is_ok(), is_enough);
    }
}

#[test]
fn long_lists_do_not_fill_the_memory() {
    let style = style(NAMES, AUTHOR, "<layout/>");
    // Every name but the last one differs only where nobody can see it.
    let names = |given: &str| {
        let names: Vec<String> = (0..50).map(|i| format!("N{i} {given}")).collect();
        format!("T | {}; {given} | 1", names.join("; "))
    };
    let document = document(&style, &[&names("A"), &names("B")]);
    let cites = citations(&document);
    assert!(cites[0].ends_with("N49, A") && cites[1].ends_with("N49, B"));
    assert!(document.forms.iter().all(|forms| forms.len() <= MOST_FORMS));
}

#[test]
fn forgets_unused_texts() {
    let options = format!("{NAMES} {GIVEN} givenname-disambiguation-rule='all-names'");
    let style = style(&options, INITIALS, "<layout/>");
    let mut document = document(&style, &["T | Doe Ann | 1", "T | Doe Bob | 1"]);
    let mut most = 0;
    for edit in 0..2 * MOST_UNUSED {
        document.add_references([reference(1, &format!("T | Doe{edit} Bob | 1"))]);
        document.update().unwrap();
        most = most.max(document.texts.count());
    }
    assert!((MOST_UNUSED..MOST_UNUSED + 50).contains(&most), "{most}");
    document.add_references([reference(1, "T | Doe Bob | 1")]);
    document.update().unwrap();
    assert_eq!(citations(&document), ["A. Doe", "B. Doe"]);
}

#[test]
fn forgets_long_texts() {
    let options = "disambiguate-add-year-suffix='true'";
    let style = style(options, "<text variable='title'/>", "<layout/>");
    let mut document = document(&style, &["T | Doe Ann | 1"]);
    let long = "long".repeat(100_000);
    for edit in 0..40 {
        document.add_references([reference(0, &format!("{long}{edit} | Doe Ann | 1"))]);
        document.update().unwrap();
        assert!(document.texts.bytes() < 6_000_000);
    }
}

#[test]
fn sorts_by_the_given_names_that_are_added() {
    let name = "<names variable='author'><name form='short' initialize-with='. '/></names>";
    let layout = format!("{name}{YEAR}<text variable='year-suffix'/>");
    let sort = format!("<sort><key macro='names'/></sort><layout>{layout}</layout>");
    let macros = format!("<macro name='names'>{name}</macro>");
    let with_rule = |rule| {
        let options = format!(
            "{SUFFIX} disambiguate-add-givenname='true' givenname-disambiguation-rule='{rule}'"
        );
        style_with(&options, &layout, &sort, &macros)
    };
    let lines = [
        "A | Doe Zoe | 2001",
        "B | Doe Adam | 2001",
        "C | Doe Zoe | 2001",
    ];
    let by_cite = with_rule("by-cite");
    assert_eq!(
        entries(&document(&by_cite, &lines)),
        ["Z. Doe2001a", "A. Doe2001", "Z. Doe2001b"]
    );
    let all = with_rule("all-names");
    let sorted = ["A. Doe2001", "Z. Doe2001a", "Z. Doe2001b"];
    assert_eq!(entries(&document(&all, &lines)), sorted);

    // One after the other, and without the name that needs the initials.
    let mut one_by_one = document(&all, &lines[..1]);
    assert_eq!(entries(&one_by_one), ["Doe2001"]);
    for (id, line) in lines.iter().enumerate().skip(1) {
        one_by_one.add_references([reference(id, line)]);
        let cites = vec![Cite::new(id.to_string())];
        one_by_one
            .push_citation(Citation { cites, note: 0 })
            .unwrap();
        one_by_one.update().unwrap();
    }
    assert_eq!(entries(&one_by_one), sorted);
    one_by_one.remove_citation(1).unwrap();
    one_by_one.update().unwrap();
    assert_eq!(entries(&one_by_one), ["Doe2001a", "Doe2001b"]);
}
