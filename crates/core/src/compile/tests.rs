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

#[test]
fn compiles_elements_in_document_order() {
    let style = layout("<group delimiter=', ' prefix='('><text value='x' font-style='italic'/></group><text value='y'/>").unwrap();
    assert_eq!(
        (style.id(), style.title(), style.uses_notes()),
        ("urn:t", "T", true)
    );
    let [group, x, y] = style.nodes[..] else {
        panic!("{:?}", style.nodes)
    };
    assert_eq!([group.end, x.end, y.end], [2, 2, 3]);
    assert_eq!(style.strings.get(group.prefix), "(");
    assert!(
        matches!(group.kind, Kind::Group { delimiter } if style.strings.get(delimiter) == ", ")
    );
    assert!(matches!(y.kind, Kind::Value(text) if style.strings.get(text) == "y"));
    assert!(x.format.font_style.is_some());
    let layout = &style.citation.layouts[0];
    assert_eq!(
        (layout.nodes.clone(), style.strings.get(layout.delimiter)),
        (0..3, "; ")
    );
    assert!(!style.has_bibliography());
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
fn refuses_broken_structure() {
    for bad in [
        "<text/>",
        "<text value='a' font-style='slanted'/>",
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
