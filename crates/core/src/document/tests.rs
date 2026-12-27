use super::*;
use crate::error::ErrorKind;
use crate::style::StyleFile;

const TITLE: &str = "<text variable='title'/>";
const NUMBER: &str = "<text variable='citation-number'/>";

fn style(citation: &str, bibliography: &str) -> Box<Style> {
    style_with(citation, bibliography, "")
}

fn style_with(citation: &str, bibliography: &str, macros: &str) -> Box<Style> {
    parsed(&format!(
        "{macros}<citation>{citation}</citation><bibliography>{bibliography}</bibliography>"
    ))
}

fn parsed(content: &str) -> Box<Style> {
    with_class("note", content)
}

fn with_class(class: &str, content: &str) -> Box<Style> {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='{class}' version='1.0'>\
         <info><title>T</title><id>i</id></info>{content}</style>"
    );
    match StyleFile::parse(xml.as_bytes(), &Limits::default()) {
        Ok(StyleFile::Independent(style)) => style,
        other => panic!("{other:?}"),
    }
}

/// A document with four references whose titles are the same as their ids.
fn document(style: &Style) -> Document<'_> {
    let format = OutputFormat::Plain;
    let mut document = Document::new(style, None, &[], format, Limits::default());
    document.add_references(references(
        r#"[{"id": "d", "title": "d"}, {"id": "b", "title": "b"},
            {"id": "a", "title": "a"}, {"id": "c", "title": "c"}]"#,
    ));
    document
}

fn references(json: &str) -> Vec<Reference> {
    Reference::parse_all(json.as_bytes(), &Limits::default()).unwrap()
}

fn cite(ids: &str) -> Citation {
    Citation {
        cites: ids.split(' ').map(Cite::new).collect(),
        note: 0,
    }
}

fn show(document: &Document) -> String {
    let citations = (0..document.citation_count()).map(|i| document.citation(i).unwrap());
    let entries = document.bibliography().map(|entry| entry.text);
    let citations: Vec<&str> = citations.collect();
    let entries: Vec<&str> = entries.collect();
    format!("{} / {}", citations.join("; "), entries.join(" "))
}

fn changes(citations: &[usize], entries: &[usize], order: bool) -> Changes {
    Changes {
        citations: citations.to_vec(),
        entries: entries.to_vec(),
        order,
    }
}

#[test]
fn numbers_follow_the_bibliography() {
    let citation = format!("<layout delimiter=','>{NUMBER}</layout>");
    let layout = format!("<layout>{NUMBER}{TITLE}</layout>");
    for (sort, expected) in [
        ("", "1,2; 3 / 1b 2a 3c 4d"),
        (
            "<sort><key variable='title'/></sort>",
            "2,1; 3 / 1a 2b 3c 4d",
        ),
        (
            "<sort><key variable='citation-number' sort='descending'/></sort>",
            "4,3; 2 / 1d 2c 3a 4b",
        ),
    ] {
        let style = style(&citation, &format!("{sort}{layout}"));
        let mut document = document(&style);
        document.push_citation(cite("b a")).unwrap();
        document.push_citation(cite("c")).unwrap();
        document.set_uncited(["d", "a"]).unwrap();
        document.update().unwrap();
        assert_eq!(show(&document), expected);
    }
}

#[test]
fn sorts_the_cites_of_a_citation() {
    let citation = "<layout delimiter=','><text variable='title'/></layout>";
    let layout = format!("<layout>{TITLE}</layout>");
    for (key, expected) in [
        ("variable='title'", "a,b,d / d b a"),
        ("variable='title' sort='descending'", "d,b,a / d b a"),
        ("variable='citation-number'", "d,b,a / d b a"),
    ] {
        let style = style(&format!("<sort><key {key}/></sort>{citation}"), &layout);
        let mut document = document(&style);
        document.push_citation(cite("d b a")).unwrap();
        document.update().unwrap();
        assert_eq!(show(&document), expected);
    }
}

#[test]
fn reports_what_an_edit_changes() {
    let layout = format!("<layout>{NUMBER}{TITLE}</layout>");
    let sort = "<sort><key variable='title'/></sort>";
    let style = style(&layout, &format!("{sort}{layout}"));
    let mut document = document(&style);
    document.push_citation(cite("b")).unwrap();
    document.push_citation(cite("d")).unwrap();
    assert_eq!(document.update(), Ok(changes(&[0, 1], &[0, 1], true)));
    assert_eq!(document.update(), Ok(Changes::default()));

    document.insert_citation(1, cite("c")).unwrap();
    assert_eq!(document.update(), Ok(changes(&[1, 2], &[1, 2], true)));
    assert_eq!(show(&document), "1b; 2c; 3d / 1b 2c 3d");

    document.move_citation(0, 2).unwrap();
    assert_eq!(document.update(), Ok(Changes::default()));
    assert_eq!(show(&document), "2c; 3d; 1b / 1b 2c 3d");

    document.add_references(references(r#"[{"id": "d", "title": "e"}]"#));
    assert_eq!(document.update(), Ok(changes(&[1], &[2], false)));

    document.replace_citation(2, cite("c")).unwrap();
    assert_eq!(document.update(), Ok(changes(&[0, 1, 2], &[0, 1], true)));
    assert_eq!(document.remove_citation(0), Ok(cite("c")));
    assert_eq!(document.update(), Ok(Changes::default()));
    assert_eq!(show(&document), "2e; 1c / 1c 2e");
}

#[test]
fn a_style_without_a_bibliography_has_no_order() {
    let xml = "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0'>\
         <info><title>T</title><id>i</id></info>\
         <citation><layout><text variable='title'/></layout></citation></style>";
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &Limits::default())
    else {
        panic!("not a style: {xml}");
    };
    let mut document = document(&style);
    document.push_citation(cite("a")).unwrap();
    assert_eq!(document.update(), Ok(changes(&[0], &[], false)));
}

#[test]
fn renders_moved_citations_again_only_if_the_position_matters() {
    let condition = "<choose><if position='first'><text value='first'/></if></choose>";
    for (layout, expected) in [
        (TITLE.to_owned(), &[][..]),
        (format!("{TITLE}{condition}"), &[0, 1][..]),
    ] {
        let style = style(&format!("<layout>{layout}</layout>"), "<layout/>");
        let mut document = document(&style);
        document.push_citation(cite("b")).unwrap();
        document.push_citation(cite("b")).unwrap();
        document.update().unwrap();
        document.move_citation(0, 1).unwrap();
        assert_eq!(document.update().unwrap().citations, expected);
    }
}

#[test]
fn refuses_what_does_not_exist() {
    let layout = format!("<layout>{TITLE}</layout>");
    let style = style(&layout, &layout);
    let mut document = document(&style);
    let error = document.push_citation(cite("a x")).unwrap_err();
    assert_eq!(error.to_string(), "there is no reference \"x\"");
    assert!(document.insert_citation(1, cite("a")).is_err());
    assert!(document.set_note(0, 1).is_err());
    assert!(document.move_citation(0, 0).is_err());
    assert!(document.set_uncited(["x"]).is_err());

    document.push_citation(cite("a")).unwrap();
    assert!(document.remove_reference("a").is_err());
    document.remove_citation(0).unwrap();
    document.remove_reference("a").unwrap();
    assert!(document.remove_reference("a").is_err());
    assert!(document.push_citation(cite("a")).is_err());
    // The next reference takes over the place of the removed one.
    document.add_references(references(r#"[{"id": "x", "title": "x"}]"#));
    document.push_citation(cite("x b")).unwrap();
    document.update().unwrap();
    assert_eq!(show(&document), "xb / x b");
}

#[test]
fn names_what_exceeds_a_limit() {
    let layout = format!("<layout>{TITLE}</layout>");
    let style = style(&layout, &layout);
    let limits = Limits {
        output_bytes: 10,
        ..Limits::default()
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
    document.add_references(references(r#"[{"id": "a", "title": "longer than that"}]"#));
    document.set_uncited(["a"]).unwrap();
    let error = document.update().unwrap_err();
    assert_eq!(
        error.to_string(),
        "reference \"a\": more than 10 bytes of output"
    );
    document.set_uncited([]).unwrap();
    assert_eq!(document.update(), Ok(Changes::default()));
}

#[test]
fn a_failed_update_changes_nothing() {
    let layout = format!("<layout>{TITLE}</layout>");
    let style = style(&layout, &layout);
    let limits = Limits {
        output_bytes: 10,
        ..Limits::default()
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
    let long = r#"[{"id": "a", "title": "a"}, {"id": "b", "title": "longer than that"}]"#;
    document.add_references(references(long));
    document.push_citation(cite("a")).unwrap();
    document.push_citation(cite("b")).unwrap();
    assert!(document.update().is_err());
    assert_eq!(document.citation(0), None);
    document.remove_citation(1).unwrap();
    assert_eq!(document.update(), Ok(changes(&[0], &[0], true)));
}

#[test]
fn renders_citations_without_adding_them() {
    let layout = format!("<layout>{NUMBER}{TITLE}</layout>");
    let style = style(&layout, &layout);
    let mut document = document(&style);
    assert!(document.render_citation(&cite("a")).is_err());
    document.set_uncited(["b", "a"]).unwrap();
    document.update().unwrap();
    assert_eq!(document.render_citation(&cite("a")).unwrap(), "2a");
    assert_eq!(document.update(), Ok(Changes::default()));
}

#[test]
fn sorts_cites_that_never_stood_together() {
    let sorted = format!("<sort><key variable='title'/></sort><layout>{TITLE}</layout>");
    let style = style(&sorted, &format!("<layout>{TITLE}</layout>"));
    let mut document = document(&style);
    for id in ["b", "a"] {
        document.push_citation(cite(id)).unwrap();
    }
    document.update().unwrap();
    // One cite needs no sort key.
    assert!(
        document
            .sources
            .iter()
            .flatten()
            .all(|s| s.keys[0].is_none())
    );
    assert_eq!(document.render_citation(&cite("b a")).unwrap(), "ab");
    document.push_citation(cite("b a")).unwrap();
    document.update().unwrap();
    assert_eq!(document.citation(2), Some("ab"));
}

#[test]
fn renders_only_the_sort_keys_that_make_a_difference() {
    let keys = "<sort><key variable='title'/><key variable='genre'/><key variable='note'/></sort>";
    let layout = format!("<layout>{TITLE}</layout>");
    let style = style(&layout, &format!("{keys}{layout}"));
    let mut document = document(&style);
    document.add_references(references(
        r#"[{"id": "a", "title": "x", "genre": "2"}, {"id": "b", "title": "x", "genre": "1"},
            {"id": "c", "title": "y"}, {"id": "d", "title": "y"}, {"id": "e", "title": "z"}]"#,
    ));
    let state = |document: &Document| -> Vec<(String, usize)> {
        let entries = document.bibliography();
        let entries = entries.map(|entry| {
            let place = document.ids[entry.id] as usize;
            let keys = &document.sources[place].as_ref().unwrap().keys[1];
            let count = keys.as_ref().map_or(0, |keys| keys.count());
            (entry.id.to_owned(), count)
        });
        entries.collect()
    };
    let expect = |entries: &[(&str, usize)]| -> Vec<(String, usize)> {
        let entries = entries.iter();
        entries.map(|(id, n)| ((*id).to_owned(), *n)).collect()
    };
    document.set_uncited(["a"]).unwrap();
    document.update().unwrap();
    assert_eq!(state(&document), expect(&[("a", 0)]));
    document.set_uncited(["a", "d", "c", "e"]).unwrap();
    document.update().unwrap();
    let first = [("a", 1), ("d", 3), ("c", 3), ("e", 1)];
    assert_eq!(state(&document), expect(&first));
    // Another reference has the same first key as one that is known.
    document.set_uncited(["a", "d", "c", "e", "b"]).unwrap();
    document.update().unwrap();
    let second = [("b", 2), ("a", 2), ("d", 3), ("c", 3), ("e", 1)];
    assert_eq!(state(&document), expect(&second));
}

/// Updates the document and counts the cites and entries that are rendered.
fn count(document: &mut Document) -> usize {
    document.renderer.count = 0;
    document.update().unwrap();
    document.renderer.count
}

#[test]
fn renders_only_what_an_edit_can_change() {
    let title = format!("<layout>{TITLE}</layout>");
    let number = format!("<layout>{NUMBER}</layout>");
    let sorted = format!("<sort><key variable='title'/></sort>{title}");
    // The numbers of the bibliography only matter to the second style.
    for (style, inserted, moved) in [
        (style(&title, &sorted), 2, 0),
        (style(&number, &title), 6, 3),
    ] {
        let mut document = document(&style);
        for ids in ["d", "b", "c"] {
            document.push_citation(cite(ids)).unwrap();
        }
        assert_eq!(count(&mut document), 6);
        assert_eq!(count(&mut document), 0);
        document.push_citation(cite("d")).unwrap();
        assert_eq!(count(&mut document), 1);
        document.insert_citation(0, cite("a")).unwrap();
        assert_eq!(count(&mut document), inserted);
        // Now b is cited in front of d.
        document.move_citation(2, 1).unwrap();
        assert_eq!(count(&mut document), moved);
    }
}

#[test]
fn limits_everything_that_a_document_keeps() {
    let layout = format!("<layout>{TITLE}</layout>");
    let sort = "<sort><key variable='title'/></sort>";
    let style = style(&layout, &format!("{sort}{layout}"));
    let limits = Limits {
        document_bytes: 102,
        ..Limits::default()
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
    let title = "t".repeat(20);
    document.add_references(references(&format!(
        r#"[{{"id": "a", "title": "{title}"}}, {{"id": "b", "title": "b"}}]"#
    )));
    document.set_uncited(["b"]).unwrap();
    // The sort keys and entries take 42 bytes, and every citation takes 20.
    for _ in 0..3 {
        document.push_citation(cite("a")).unwrap();
        document.update().unwrap();
    }
    document.push_citation(cite("a")).unwrap();
    assert_eq!(
        document.update().unwrap_err().to_string(),
        "the document has more than 102 bytes of output"
    );
    document.remove_citation(0).unwrap();
    assert!(document.update().is_ok());
}

#[test]
fn limits_the_work_for_all_cites_and_entries() {
    let limits = Limits {
        render_steps: 200,
        average_render_steps: 10,
        ..Limits::default()
    };
    let many = "<group/>".repeat(150);
    let few = format!("<layout>{TITLE}</layout>");
    let key = "<key macro='m'/>";
    // Every cite, entry or sort key takes about 150 steps, and the first update takes only one.
    for (citation, bibliography) in [
        (format!("<layout>{TITLE}{many}</layout>"), few.clone()),
        (few.clone(), format!("<layout>{TITLE}{many}</layout>")),
        (few.clone(), format!("<sort>{key}</sort>{few}")),
    ] {
        let style = style_with(
            &citation,
            &bibliography,
            &format!("<macro name='m'>{many}{TITLE}</macro>"),
        );
        let format = OutputFormat::Plain;
        let mut document = Document::new(&style, None, &[], format, limits.clone());
        document.add_references(references(
            r#"[{"id": "a", "title": "a"}, {"id": "b", "title": "b"},
                {"id": "c", "title": "c"}]"#,
        ));
        document.push_citation(cite("a")).unwrap();
        document.update().unwrap();
        document.push_citation(cite("b")).unwrap();
        document.push_citation(cite("c")).unwrap();
        let error = document.update().unwrap_err();
        let expected = "the cites need more than 10 steps on average";
        assert!(error.message().ends_with(expected), "{error}");
        // Less at a time is fine.
        document.remove_citation(2).unwrap();
        document.update().unwrap();
        assert_eq!(show(&document), "a; b / a b");
    }
}

#[test]
fn returns_removed_citations_as_they_were() {
    let style = style("<layout/>", "<layout/>");
    let mut document = document(&style);
    let mut citation = cite("a b");
    citation.note = 3;
    citation.cites[1] = Cite {
        id: "b".to_owned(),
        locator: " ch. 5 ".to_owned(),
        label: "page".to_owned(),
        prefix: "see ".to_owned(),
        suffix: ".".to_owned(),
        authors: Authors::Hidden,
    };
    document.push_citation(citation.clone()).unwrap();
    assert_eq!(document.remove_citation(0), Ok(citation));
}

/// Cites such as "a" or, with a sign in front, "-a" without and "+a" with
/// nothing but the names.
fn signed(cites: &str, note: u32) -> Citation {
    let cite = |text: &str| {
        let (authors, id) = match text.split_at(1) {
            ("-", id) => (Authors::Hidden, id),
            ("+", id) => (Authors::Only, id),
            _ => (Authors::Shown, text),
        };
        Cite {
            authors,
            ..Cite::new(id)
        }
    };
    Citation {
        cites: cites.split(' ').map(cite).collect(),
        note,
    }
}

const WORKS: &str = r#"[
    {"id": "a", "title": "A", "author": [{"family": "Doe"}], "issued": "1999"},
    {"id": "b", "title": "B", "author": [{"family": "Doe"}], "issued": "2001"},
    {"id": "c", "title": "C", "author": [{"family": "Roe"}], "issued": "2002"},
    {"id": "n", "title": "N", "issued": "2003"}]"#;

#[test]
fn hides_authors_or_shows_nothing_else() {
    const LAYOUT: &str = "<layout prefix='(' suffix=')' delimiter='; '><group delimiter=', '>\
        <names variable='author'><name form='short'/>\
        <substitute><text variable='title' font-style='italic'/></substitute></names>\
        <date variable='issued'><date-part name='year'/></date></group></layout>";
    const YEARS: &str = "collapse='year' cite-group-delimiter=', '";
    for (options, cites, expected) in [
        ("", "-a", "(1999)"),
        ("", "-n", "(2003)"),
        ("", "-a b", "(1999; Doe, 2001)"),
        ("", "+a", "Doe"),
        ("", "+n", "<i>N</i>"),
        ("", "+a -a", "Doe (1999)"),
        // Names come first, since the rest has the affixes of the style.
        ("", "-a -c +a +c", "Doe; Roe (1999; 2002)"),
        ("", "a -c +c", "Roe (2002; Doe, 1999)"),
        (YEARS, "-a b", "(1999, 2001)"),
        (YEARS, "a -b", "(Doe, 1999, 2001)"),
        (YEARS, "-a c", "(1999; Roe, 2002)"),
        (YEARS, "+a -a -b", "Doe (1999, 2001)"),
    ] {
        let style = parsed(&format!("<citation {options}>{LAYOUT}</citation>"));
        let mut document = Document::new(&style, None, &[], OutputFormat::Html, Limits::default());
        document.add_references(references(WORKS));
        document.push_citation(signed(cites, 0)).unwrap();
        document.update().unwrap();
        assert_eq!(document.citation(0), Some(expected), "{options} {cites}");
    }
}

#[test]
fn labels_are_separate_values() {
    let number = "<text variable='citation-number' font-weight='bold' prefix='&lt;' suffix='> '/>";
    let title = "<text variable='title'/>";
    let left = number.replace("prefix", "display='left-margin' prefix");
    for (options, layout, label) in [
        (
            "second-field-align='flush'",
            format!("{number}{title}"),
            "<1> ",
        ),
        ("", format!("{title}{left}"), "<1> "),
        ("", format!("{number}{title}"), ""),
        (
            "second-field-align='margin'",
            format!("{title}{number}"),
            "A & B",
        ),
    ] {
        let style = parsed(&format!(
            "<citation><layout/></citation><bibliography {options}><layout>{layout}</layout></bibliography>"
        ));
        for format in [OutputFormat::Html, OutputFormat::Runs, OutputFormat::Latex] {
            let mut document = Document::new(&style, None, &[], format, Limits::default());
            document.add_references(references(r#"[{"id": "a", "title": "<i>A</i> & B"}]"#));
            document.set_uncited(["a"]).unwrap();
            document.update().unwrap();
            let entry = document.bibliography().next().unwrap();
            assert_eq!(entry.label, label, "{layout}");
            assert!(!entry.text.ends_with(label) || label.is_empty(), "{layout}");
        }
    }
}

#[test]
fn names_decide_between_equal_cites_in_groups() {
    const LAYOUT: &str = "<layout delimiter=' '><text variable='title' suffix=':'/>\
        <names variable='author'><substitute><text variable='title'/></substitute></names></layout>";
    const SORT: &str = "<sort><key variable='type'/></sort>";
    const GROUPS: &str = "cite-group-delimiter=','";
    let sorted = "A:Doe,B:Doe N:N C:Roe";
    for (class, options, sort, expected) in [
        ("in-text", GROUPS, SORT, sorted),
        (
            "in-text",
            "collapse='year' cite-group-delimiter=','",
            SORT,
            "A:Doe,B: N:N C:Roe",
        ),
        // Without keys, the user decides about the order.
        ("in-text", GROUPS, "", "C:Roe N:N A:Doe,B:Doe"),
        ("in-text", "", SORT, "C:Roe N:N A:Doe B:Doe"),
        ("note", GROUPS, SORT, "C:Roe N:N A:Doe,B:Doe"),
    ] {
        let style = with_class(
            class,
            &format!("<citation {options}>{sort}{LAYOUT}</citation>"),
        );
        let mut document = Document::new(&style, None, &[], OutputFormat::Plain, Limits::default());
        document.add_references(references(WORKS));
        document.push_citation(cite("c n a b")).unwrap();
        document.update().unwrap();
        assert_eq!(
            document.citation(0),
            Some(expected),
            "{class} {options} {sort}"
        );
    }
}

#[test]
fn authors_do_not_show_in_every_style() {
    for (layout, cites, expected) in [
        (
            "<names variable='author' prefix='[' suffix=': '/>",
            "+a",
            "Doe",
        ),
        (
            "<names variable='author' suffix=': '/><text variable='title'/>",
            "+a -a",
            "Doe (A)",
        ),
        (NUMBER, "+a", ""),
        (NUMBER, "+a -a", "(1)"),
        (NUMBER, "-a", "(1)"),
        ("<names variable='author'/>", "-a", ""),
        ("<names variable='author'/>", "+a -a", "Doe"),
        ("<names variable='author'/>", "+n -n", ""),
    ] {
        let layout = format!("<layout prefix='(' suffix=')'>{layout}</layout>");
        let style = parsed(&format!("<citation>{layout}</citation>"));
        let mut document = Document::new(&style, None, &[], OutputFormat::Html, Limits::default());
        document.add_references(references(WORKS));
        document.push_citation(signed(cites, 0)).unwrap();
        document.update().unwrap();
        assert_eq!(document.citation(0), Some(expected), "{layout} {cites}");
    }
}

#[test]
fn authors_in_the_text_are_no_cite() {
    let style = parsed(
        "<citation><layout><choose>\
        <if position='ibid'><names variable='author'/><text value=' ibid'/></if>\
        <else-if position='subsequent'><names variable='author'/><text value=' again'/></else-if>\
        <else><names variable='author'><name><name-part name='family' suffix='!'/></name></names>\
         <text variable='title' prefix=' '/></else>\
        </choose></layout></citation>",
    );
    let mut document = Document::new(&style, None, &[], OutputFormat::Html, Limits::default());
    document.add_references(references(WORKS));
    for (cites, note) in [
        ("+a", 0),
        ("a", 1),
        ("+a", 0),
        ("a", 2),
        ("+a -a", 3),
        ("c", 4),
        ("-a", 5),
    ] {
        document.push_citation(signed(cites, note)).unwrap();
    }
    document.update().unwrap();
    let expected = "Doe!; Doe! A; Doe; Doe ibid; Doe  ibid; Roe! C;  again / ";
    assert_eq!(show(&document), expected);
    // A change of nothing but the names is a change of the text.
    document.replace_citation(5, signed("+c", 4)).unwrap();
    let changed = document.update().unwrap().citations;
    assert_eq!(changed, [5]);
    assert_eq!(document.citation(5), Some("Roe!"));
}

#[test]
fn splits_locators_of_csl_m() {
    let parts = |locator: &str, csl_m| {
        let cite = Cite {
            locator: locator.to_owned(),
            ..Cite::new("a")
        };
        let known = Known::new(0, &cite, csl_m);
        let [locator, extra, ..] = known.texts();
        (known.label, locator.to_owned(), extra.to_owned())
    };
    for (text, label, locator, extra) in [
        (
            " ch.  5 |2010-12-01 x ",
            Term::Chapter,
            "5 ",
            "2010-12-01 x",
        ),
        ("5|a|b", Term::Page, "5", "a|b"),
        ("|a", Term::Page, "", "a"),
        ("5|", Term::Page, "5", ""),
        ("  ", Term::Page, "", ""),
        ("n. |", Term::Note, "", ""),
    ] {
        let expected = (label, locator.to_owned(), extra.to_owned());
        assert_eq!(parts(text, true), expected, "{text}");
    }
    assert_eq!(parts("5|a", false).1, "5|a");
}

/// Renders each reference in a citation and returns these with the entries.
fn csl_m(attributes: &str, bibliography: &str, layout: &str, items: &str) -> String {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>\
         <info><title>T</title><id>i</id></info><citation><layout>{layout}</layout></citation>\
         <bibliography {attributes}>{bibliography}<layout>{layout}</layout></bibliography></style>"
    );
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &Limits::default())
    else {
        panic!("not a style: {xml}");
    };
    let format = OutputFormat::Plain;
    let mut document = Document::new(&style, None, &[], format, Limits::default());
    let references = references(items);
    let ids: Vec<String> = references.iter().map(|r| r.id().to_owned()).collect();
    document.add_references(references);
    for (note, id) in (1..).zip(ids) {
        let cites = vec![Cite::new(id)];
        document.push_citation(Citation { cites, note }).unwrap();
    }
    document.update().unwrap();
    let citations: Vec<_> = (0..document.citation_count())
        .map(|i| document.citation(i).unwrap())
        .collect();
    let entries: Vec<_> = document.bibliography().map(|entry| entry.text).collect();
    format!("{} | {}", citations.join(" "), entries.join(" "))
}

#[test]
fn csl_m_can_leave_references_out_of_the_bibliography() {
    let items = r#"[{"id": "a", "type": "book"}, {"id": "b", "type": "chapter"},
        {"id": "c", "type": "map", "genre": "x"}, {"id": "d", "type": "map"}]"#;
    let sort = "<sort><key variable='type' sort='descending'/></sort>";
    // The numbers of the entries have no gaps.
    let show = |attributes| csl_m(attributes, sort, NUMBER, items);
    assert_eq!(show(""), "1 2 3 4 | 1 2 3 4");
    assert_eq!(show("exclude-types='book map'"), "2 1 3 4 | 1");
    assert_eq!(show("exclude-with-fields='genre title'"), "1 2 4 3 | 1 2 3");
    assert_eq!(show("exclude-types='unknown'"), "1 2 3 4 | 1 2 3 4");
}

#[test]
fn chapters_know_their_container() {
    let items = r#"[
        {"id": "a", "type": "chapter", "title": "a", "container-title": "C"},
        {"id": "b", "type": "chapter", "title": "b", "container-title": "C"},
        {"id": "c", "type": "chapter", "title": "c", "container-title": "D"},
        {"id": "d", "type": "chapter", "title": "d"},
        {"id": "e", "type": "chapter", "title": "e"},
        {"id": "f", "type": "chapter", "title": "f", "container-title": "C", "edition": "2"},
        {"id": "g", "type": "book", "title": "g", "container-title": "C"},
        {"id": "h", "type": "chapter", "title": "h", "container-title": "C"}]"#;
    let test = "<text variable='title'/><choose><if container-multiple='true'>\
         <text value='*'/></if></choose>\
         <choose><if position='container-subsequent'><text value='+'/></if>\
         <else-if container-subsequent='true'><text value='+'/></else-if></choose>\
         <text variable='first-container-reference-note-number'/>";
    let show = |attributes| csl_m(attributes, "", test, items);
    let citations = "a* b*+1 c d e f g h*+1 | ";
    for (attributes, expected) in [
        ("", "a b c d e f g h | a b c d e f g h".to_owned()),
        (
            "track-containers='chapter'",
            citations.to_owned() + "a* b*+ c d e f g h*+",
        ),
        (
            "consolidate-containers='chapter'",
            citations.to_owned() + "a* c d e f g",
        ),
    ] {
        assert_eq!(show(attributes), expected);
    }
}

/// The text of an entry for a reference with these fields.
fn entry(layout: &str, fields: &str) -> String {
    let item =
        format!(r#"[{{"id": "1", "type": "book", "title": "T", "edition": "2", {fields}}}]"#);
    let shown = csl_m("", "", layout, &item);
    let (cite, entry) = shown.split_once(" | ").unwrap();
    assert_eq!(cite, entry);
    entry.to_owned()
}

#[test]
fn a_translation_stands_together_with_the_original() {
    let layout = "<text variable='title'/><text variable='edition' prefix=' '/>\
         <names variable='translator' prefix=' '/><text variable='publisher' prefix=' '/>\
         <alternative prefix=' (' suffix=')'><alternative-text/></alternative>";
    let multi = r#""multi": {"_keys": {"title": {"en-GB": "GB", "en": "E", "de": "D"}}}"#;
    let note = r#""note": "alt-translator: Doe||Ann\nalt-translator: Roe||Bo\nalt-publisher: P""#;
    for (fields, expected) in [
        (format!(r#""language": "fr>en", {multi}"#), "T 2 (E)"),
        (format!(r#""language": "en<fr", {multi}"#), "T 2 (E)"),
        (format!(r#""language": "fr>en-GB", {multi}"#), "T 2 (GB)"),
        (format!(r#""language": "fr>de-AT", {multi}"#), "T 2 (D)"),
        (format!(r#""language": "fr>es", {multi}"#), "T 2"),
        (format!(r#""language": "fr", {multi}, {note}"#), "T 2"),
        (format!(r#""language": "?>en", {multi}, {note}"#), "T 2"),
        (
            format!(r#""language": "fr>en", {note}"#),
            "T 2 ( Ann Doe, Bo Roe P)",
        ),
        (
            format!(r#""language": "fr>en", {multi}, "alt-title": "A", "alt-publisher": "K""#),
            "T 2 (A K)",
        ),
        (r#""language": "fr>en""#.to_owned(), "T 2"),
    ] {
        assert_eq!(entry(layout, &fields), expected, "{fields}");
    }
}

#[test]
fn an_alternative_does_not_contain_another_one() {
    let mode = "<choose><if context='alternative'><text value='a'/></if>\
         <else><text value='m'/></else></choose>";
    let layout = format!(
        "{mode}<text variable='title'/><alternative-text/><alternative prefix='('>{mode}\
         <alternative><text value='x'/></alternative><alternative-text/></alternative>\
         {mode}<choose><if type='map'><text value='!'/></if></choose>"
    );
    let fields = r#""language": "fr>en", "alt-title": "A", "alt-type": "map""#;
    assert_eq!(entry(&layout, fields), "mT(aaAa!m");
}

#[test]
fn sections_of_a_law_share_an_entry() {
    let items = r#"[
        {"id": "a", "type": "legislation", "title": "L", "section": "1", "jurisdiction": "us"},
        {"id": "b", "type": "book", "title": "L"},
        {"id": "c", "type": "legislation", "title": "L", "section": "2", "jurisdiction": "us"},
        {"id": "d", "type": "legislation", "title": "L", "jurisdiction": "de"},
        {"id": "e", "type": "bill"}, {"id": "f", "type": "bill"}]"#;
    // They have the same number.
    assert_eq!(csl_m("", "", NUMBER, items), "1 2 1 3 4 5 | 1 2 3 4 5");
}

#[test]
fn the_section_of_a_law_starts_the_locator() {
    let layout = "<choose><if position='ibid-with-locator'><text value='ibid+'/></if>\
        <else-if position='ibid'><text value='ibid'/></else-if>\
        <else-if position='subsequent'><text value='later'/></else-if></choose>\
        <text variable='locator' prefix='='/>";
    let items = r#"[{"id": "a", "type": "bill", "title": "L", "section": "1"},
        {"id": "b", "type": "bill", "title": "L", "section": "art. 2"},
        {"id": "c", "type": "bill", "title": "L"},
        {"id": "d", "type": "bill", "title": "M", "section": "1"},
        {"id": "e", "type": "book", "title": "L", "section": "1"}]"#;
    let cites = ["a", "a", "b", "b (4)", "c", "d", "e", "e 5", "e"];
    for (version, expected) in [
        (
            "1.1mlz1",
            "=1|ibid=1|ibid+=2|ibid+=2(4)|later|=1||ibid+=5|later",
        ),
        ("1.0", "|ibid||ibid+=(4)||||ibid+=5|later"),
    ] {
        let xml = format!(
            "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='{version}'>\
             <info><title>T</title><id>i</id></info>\
             <citation><layout>{layout}</layout></citation></style>"
        );
        let style = StyleFile::parse(xml.as_bytes(), &Limits::default());
        let Ok(StyleFile::Independent(style)) = style else {
            panic!("not a style: {xml}");
        };
        let format = OutputFormat::Plain;
        let mut document = Document::new(&style, None, &[], format, Limits::default());
        document.add_references(references(items));
        for (note, cite) in (1..).zip(cites) {
            let (id, locator) = cite.split_once(' ').unwrap_or((cite, ""));
            let cites = vec![Cite {
                locator: locator.to_owned(),
                ..Cite::new(id)
            }];
            document.push_citation(Citation { cites, note }).unwrap();
        }
        document.update().unwrap();
        let citations = (0..cites.len()).map(|i| document.citation(i).unwrap());
        assert_eq!(citations.collect::<Vec<_>>().join("|"), expected);
    }
}

#[test]
fn a_court_is_only_an_author_at_the_start() {
    let items = r#"[{"id": "a", "title": "A", "authority": "Court"},
        {"id": "b", "title": "B", "authority": "Court"}]"#;
    let court = "<names variable='authority'/>";
    let title = "<text variable='title' prefix=' ' suffix=' '/>";
    let number = "<text variable='citation-number'/>";
    let show = |layout: &str| {
        let shown = csl_m("subsequent-author-substitute='-'", "", layout, items);
        shown.split_once(" | ").unwrap().1.to_owned()
    };
    assert_eq!(show(&format!("{court}{title}")), "Court A  - B ");
    assert_eq!(show(&format!("{number}{court}")), "1Court 2-");
    assert_eq!(show(&format!("{title}{court}")), " A Court  B Court");
}

#[test]
fn cites_follow_numbers_that_are_not_shown() {
    let citation = format!(
        "<sort><key variable='citation-number'/></sort><layout delimiter=','>{TITLE}</layout>"
    );
    let style = style(&citation, &format!("<layout>{TITLE}</layout>"));
    let mut document = document(&style);
    document.push_citation(cite("a b")).unwrap();
    document.update().unwrap();
    assert_eq!(show(&document), "a,b / a b");
    // The numbers change places, but nothing else does.
    document.insert_citation(0, cite("b")).unwrap();
    assert_eq!(document.update().unwrap().citations, [0, 1]);
    assert_eq!(show(&document), "b; b,a / b a");
}

#[test]
fn the_spaces_of_a_term_merge_with_the_delimiter() {
    let xml = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.1mlz1'>\
         <info><title>T</title><id>i</id></info>\
         <locale><terms><term name='edition'> %s edn.</term></terms></locale>\
         <citation><layout><group delimiter=' '>{TITLE}<number variable='edition'/></group>\
         </layout></citation></style>"
    );
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(xml.as_bytes(), &Limits::default())
    else {
        panic!("not a style: {xml}");
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, Limits::default());
    document.add_references(references(r#"[{"id": "a", "title": "T", "edition": "2"}]"#));
    document.push_citation(cite("a")).unwrap();
    document.update().unwrap();
    assert_eq!(document.citation(0), Some("T 2 edn."));
}

#[test]
fn references_can_be_rendered_each_for_itself() {
    let style = parsed(
        "<citation disambiguate-add-year-suffix='true'><layout prefix='(' suffix=')'>\
         <names variable='author'/><date variable='issued' prefix=' '><date-part name='year'/></date>\
         </layout></citation><bibliography second-field-align='flush' subsequent-author-substitute='-'>\
         <layout><text variable='citation-number' suffix='. '/><names variable='author'/>\
         </layout></bibliography>",
    );
    let limits = Limits::default();
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits.clone());
    let twins = r#"[{"id": "a", "author": [{"family": "Doe"}], "issued": {"raw": "1999"}},
        {"id": "b", "author": [{"family": "Doe"}], "issued": {"raw": "1999"}}]"#;
    document.add_references(references(twins));
    for id in ["a", "b"] {
        document.push_citation(cite(id)).unwrap();
    }
    document.update().unwrap();
    let texts = |document: &Document| {
        let entries = document.bibliography().map(|entry| entry.text.to_owned());
        let citations = (0..2).map(|index| document.citation(index).unwrap().to_owned());
        citations.chain(entries).collect::<Vec<_>>()
    };
    let before = texts(&document);
    assert_eq!(before, ["(Doe 1999a)", "(Doe 1999b)", "1. Doe", "2. -"]);
    let mut same = references(twins);
    same.push(same[0].clone());
    let each = document.render_each(same).unwrap();
    assert_eq!(each.len(), 3);
    for rendered in each.into_iter().map(Result::unwrap) {
        assert_eq!(rendered.citation, "(Doe 1999)");
        assert_eq!((&*rendered.text, &*rendered.label), ("1. Doe", "1. "));
    }
    // The document did not notice.
    assert_eq!(texts(&document), before);
    assert_eq!(document.update().unwrap(), Changes::default());
    assert_eq!(document.render_each([]).unwrap(), []);
}

#[test]
fn a_reference_that_exceeds_a_limit_does_not_stop_the_others() {
    let style = parsed(
        "<citation><layout><text variable='title'/></layout></citation>\
         <bibliography><layout><text variable='title'/></layout></bibliography>",
    );
    let title =
        |id: &str, length| format!(r#"{{"id": "{id}", "title": "{}"}}"#, "x".repeat(length));
    let (a, b, c) = (title("a", 10), title("b", 20), title("c", 10));
    let data = references(&format!("[{a}, {b}, {c}]"));
    // The steps are for all references together, so they do not suffice for the last one.
    for (limits, works) in [
        (
            Limits {
                output_bytes: 15,
                ..Limits::default()
            },
            [true, false, true],
        ),
        (
            Limits {
                render_steps: 3,
                average_render_steps: 0,
                ..Limits::default()
            },
            [true, false, false],
        ),
    ] {
        let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
        document.add_references(references(r#"[{"id": "d", "title": "D"}]"#));
        let each = document.render_each(data.clone()).unwrap();
        assert_eq!(each.iter().map(Result::is_ok).collect::<Vec<_>>(), works);
        assert_eq!(each[0].as_ref().unwrap().text, "x".repeat(10));
        let error = each[1].as_ref().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Limit);
        let message = error.to_string();
        assert!(message.starts_with("reference \"b\": "), "{message}");
        assert_eq!(message.matches("reference").count(), 1);
        if let Ok(last) = &each[2] {
            assert_eq!(Some(last), each[0].as_ref().ok());
        }
        document.set_uncited(["d"]).unwrap();
    }
}

#[test]
fn single_references_share_the_limit_for_the_size() {
    let style = parsed("<citation><layout><text variable='title'/></layout></citation>");
    let limits = Limits {
        document_bytes: 50,
        ..Limits::default()
    };
    let mut document = Document::new(&style, None, &[], OutputFormat::Plain, limits);
    let title = "x".repeat(20);
    let data = references(&format!(r#"[{{"id": "a", "title": "{title}"}}]"#));
    let mut render = |count| document.render_each(vec![data[0].clone(); count]);
    assert!(render(2).is_ok());
    let error = render(3).unwrap_err().to_string();
    assert_eq!(error, "the document has more than 50 bytes of output");
}
