use super::*;
use crate::ErrorKind;

/// A style with the given root children in front of the citation.
fn file(version: &str, before: &str, layout: &str) -> String {
    format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='{version}'>\
         <info><title> T </title><id>urn:t</id></info>{before}\
         <citation><layout delimiter='; ' suffix='.'>{layout}</layout></citation></style>"
    )
}

fn compile_file(xml: &str) -> Result<Style> {
    match compile(xml.as_bytes(), &Limits::default())? {
        StyleFile::Independent(style) => Ok(*style),
        StyleFile::Dependent(_) => panic!("dependent"),
    }
}

/// Compiles a plain style with this layout.
fn layout(xml: &str) -> Result<Style> {
    compile_file(&file("1.0", "", xml))
}

fn kinds(style: &Style) -> Vec<Kind> {
    style.nodes.iter().map(|n| n.kind).collect()
}

#[test]
fn compiles_elements_in_document_order() {
    let style = layout(
        "<group delimiter=', ' prefix='('><text variable='title' form='short' font-style='italic'/><text value='x'/></group>\
         <text term='and'/><number variable='volume' form='roman'/><label variable='page' plural='never'/>",
    )
    .unwrap();
    assert_eq!(
        (style.id(), style.title(), style.uses_notes()),
        ("urn:t", "T", true)
    );
    let sym = |s: &str| {
        style
            .nodes
            .iter()
            .flat_map(|n| {
                [
                    n.prefix,
                    match n.kind {
                        Kind::Value(sym) | Kind::Group { delimiter: sym } => sym,
                        _ => Sym::default(),
                    },
                ]
            })
            .find(|&sym| style.strings.get(sym) == s)
            .unwrap()
    };
    assert_eq!(
        kinds(&style),
        [
            Kind::Group {
                delimiter: sym(", ")
            },
            Kind::Variable {
                variable: Variable::Title,
                short: true
            },
            Kind::Value(sym("x")),
            Kind::Term {
                term: Term::And,
                form: TermForm::Long,
                plural: false
            },
            Kind::Number {
                variable: Variable::Volume,
                form: NumberForm::Roman
            },
            Kind::Label {
                variable: Variable::Page,
                form: TermForm::Long,
                plural: Plural::Never
            },
        ]
    );
    assert_eq!(
        style.nodes.iter().map(|n| n.end).collect::<Vec<_>>(),
        [3, 2, 3, 4, 5, 6]
    );
    assert_eq!(style.nodes[0].prefix, sym("("));
    assert!(style.nodes[1].format.font_style.is_some());
    let layout = &style.citation.layouts[0];
    assert_eq!(layout.nodes, 0..6);
    assert_eq!(style.strings.get(layout.delimiter), "; ");
    assert!(!style.has_bibliography() && style.warnings().is_empty());
}

#[test]
fn reads_dependent_styles() {
    let xml = "<style xmlns='http://purl.org/net/xbiblio/csl' version='1.0' default-locale='de-AT'><info><id>a</id><title>A</title>\
         <link href='urn:self' rel='self'/><link href='urn:parent' rel='independent-parent'/></info></style>";
    match compile(xml.as_bytes(), &Limits::default()).unwrap() {
        StyleFile::Dependent(style) => {
            assert_eq!(
                (style.id(), style.title(), style.parent()),
                ("a", "A", "urn:parent")
            );
            assert_eq!(style.default_locale(), Some("de-AT"));
        }
        StyleFile::Independent(_) => panic!("independent"),
    }
    let orphan = xml.replace("independent-parent", "template");
    assert!(compile(orphan.as_bytes(), &Limits::default()).is_err());
}

#[test]
fn warns_about_unknown_words() {
    let style = layout("<text variable='shoe-size'/><text term='hello'/><label variable='x'/><text variable='issued'/>").unwrap();
    assert_eq!(style.warnings().len(), 4);
    assert_eq!(kinds(&style)[..3], [Kind::Unknown; 3]);
    let many = "<text term='hello'/>".repeat(1000);
    assert_eq!(layout(&many).unwrap().warnings().len(), MAX_WARNINGS);
}

#[test]
fn refuses_broken_structure() {
    for bad in [
        "<text/>",
        "<text value='a' variable='title'/>",
        "<text value='a' font-style='slanted'/>",
        "<number/>",
        "<layout/>",
        "<if type='book'/>",
        "<choose/>",
        "<choose><else/></choose>",
        "<choose><text value='a'/></choose>",
        "text",
    ] {
        assert_eq!(layout(bad).unwrap_err().kind(), ErrorKind::Invalid, "{bad}");
    }
    let good = file("1.0", "", "");
    for (from, to) in [
        ("1.0", "2.0"),
        ("class='note'", ""),
        ("<layout", "<sort/><layout"),
        ("</citation>", "</citation><citation><layout/></citation>"),
    ] {
        assert!(compile_file(&good.replacen(from, to, 1)).is_err(), "{to}");
    }
}
