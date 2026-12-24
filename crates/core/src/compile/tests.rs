use super::*;
use crate::ErrorKind;
use crate::condition::Context;
use crate::condition::{Condition, Match, Test};
use crate::csl_m::Extra;
use crate::csl_m::{GroupTest, InstitutionParts};
use crate::date_format::{DateForm, DateParts};
use crate::format::Display;
use crate::names::Affixed;
use crate::names::{And, NameForm};
use crate::options::{Collapse, PageRangeFormat, SecondFieldAlign};
use crate::strings::Sym;
use crate::style::{Kind, NumberForm, Plural};
use crate::vocab::{Term, TermForm, Variable};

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

fn with_macros(macros: &str, layout: &str) -> Result<Style> {
    compile_file(&file("1.0", macros, layout))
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
                has_form: false,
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
fn names_the_locale_files_it_needs() {
    let style = |code: &str| {
        compile_file(
            &file("1.0", "", "").replace("class", &format!("default-locale='{code}' class")),
        )
        .unwrap()
    };
    assert_eq!(style("de-CH").locales(None), ["de-CH", "de-DE", "en-US"]);
    assert_eq!(style("de-CH").locales(Some("fr")), ["fr-FR", "en-US"]);
    assert_eq!(style("../../etc/passwd").locales(Some("../x")), ["en-US"]);
}

#[test]
fn links_macros_whatever_their_order() {
    let style = with_macros(
        "<macro name='a'><text macro='b'/></macro><macro name='b'><text value='x'/></macro>",
        "<text macro='a'/>",
    )
    .unwrap();
    let ranges: Vec<_> = style.macros.iter().map(|m| m.nodes.clone()).collect();
    assert_eq!(ranges, [Some(0..1), Some(1..2)]);
    assert_eq!(
        (style.nodes[0].kind, style.nodes[2].kind),
        (Kind::Macro(1), Kind::Macro(0))
    );
}

#[test]
fn refuses_circular_macros() {
    let circle = "<macro name='a'><text macro='b'/></macro><macro name='b'><group><text macro='a'/></group></macro>";
    for layout in ["<text macro='a'/>", "<text value='unused'/>"] {
        assert_eq!(
            with_macros(circle, layout).unwrap_err().message(),
            "macros call each other in a circle"
        );
    }
    assert!(with_macros("<macro name='a'><text macro='a'/></macro>", "").is_err());
}

#[test]
fn limits_nested_macro_calls() {
    let chain = |length: usize| {
        let calls: String = (1..length)
            .map(|i| format!("<macro name='{i}'><text macro='{}'/></macro>", i + 1))
            .collect();
        with_macros(
            &format!("{calls}<macro name='{length}'><text value='x'/></macro>"),
            "<text macro='1'/>",
        )
    };
    assert!(chain(64).is_ok());
    assert_eq!(chain(65).unwrap_err().kind(), ErrorKind::Limit);
    assert_eq!(chain(20_000).unwrap_err().kind(), ErrorKind::Limit);
}

#[test]
fn accepts_macros_that_multiply_their_calls() {
    // Real styles expand to a million elements, so this is not refused here.
    // The work is counted while rendering.
    let double: String = (1..60)
        .map(|i| {
            let call = format!("<text macro='{}'/>", i + 1);
            format!("<macro name='{i}'>{call}{call}</macro>")
        })
        .collect();
    assert!(with_macros(&format!("{double}<macro name='60'/>"), "<text macro='1'/>").is_ok());
}

#[test]
fn is_strict_with_macros_in_plain_styles_only() {
    let double =
        "<macro name='a'><text value='1'/></macro><macro name='a'><text value='2'/></macro>";
    for (macros, layout) in [(double, ""), ("", "<text macro='b'/>")] {
        assert_eq!(
            compile_file(&file("1.0", macros, layout))
                .unwrap_err()
                .kind(),
            ErrorKind::Invalid
        );
        assert_eq!(
            compile_file(&file("1.1mlz1", macros, layout))
                .unwrap()
                .warnings()
                .len(),
            1
        );
    }
    let style = compile_file(&file("1.1mlz1", double, "")).unwrap();
    assert_eq!(style.nodes.len(), 1, "the first definition counts");
}

#[test]
fn warns_about_unknown_words() {
    let style = layout("<text variable='shoe-size'/><text term='hello'/><label variable='x'/><text variable='issued'/>").unwrap();
    assert_eq!(style.warnings().len(), 4);
    let kinds = kinds(&style);
    assert_eq!([kinds[0], kinds[2]], [Kind::Unknown; 2]);
    assert!(matches!(kinds[1], Kind::OwnTerm { .. }));
    let many = "<text term='hello'/>".repeat(1000);
    assert_eq!(layout(&many).unwrap().warnings().len(), MAX_WARNINGS);
}

#[test]
fn compiles_branches() {
    let style = layout(
        "<choose><if type='book'><text value='1'/></if><else-if variable='title volume' match='any'/><else><text value='2'/></else></choose>",
    )
    .unwrap();
    let branch = |matches, first, count| {
        Kind::Branch(Some(Condition {
            matches,
            first,
            count,
        }))
    };
    let kinds = kinds(&style);
    assert_eq!(
        [kinds[0], kinds[1]],
        [Kind::Choose, branch(Match::All, 0, 1)]
    );
    assert_eq!(
        [kinds[3], kinds[4]],
        [branch(Match::Any, 1, 2), Kind::Branch(None)]
    );
    assert_eq!(
        style.nodes.iter().map(|n| n.end).collect::<Vec<_>>(),
        [6, 3, 3, 4, 6, 6]
    );
}

#[test]
fn compiles_names() {
    let style = layout(
        "<names variable='author editor' delimiter=' / ' prefix='['><label form='short'/><name form='short' and='text' suffix='!'>\
         <name-part name='family' font-variant='small-caps'/></name><et-al term='and others' font-style='italic'/><label form='verb'/></names>",
    )
    .unwrap();
    let names = &style.names[0];
    assert_eq!(style.nodes[0].kind, Kind::Names(0));
    assert_eq!(style.strings.get(style.nodes[0].prefix), "[");
    assert_eq!(style.name_variables, [Variable::Author, Variable::Editor]);
    assert_eq!((names.first_variable, names.variable_count), (0, 2));
    assert_eq!(
        style.strings.get(names.options[0].names_delimiter.unwrap()),
        " / "
    );
    assert_eq!(names.options[0].form, Some(NameForm::Short));
    assert_eq!(style.strings.get(names.name.suffix), "!");
    assert!(names.family.format.font_variant.is_some() && names.given == Affixed::default());
    assert_eq!(names.et_al.term, Term::AndOthers);
    assert_eq!(names.label_before.map(|l| l.form), Some(TermForm::Short));
    assert_eq!(names.label_after.map(|l| l.form), Some(TermForm::Verb));
}

#[test]
fn short_substitutes_look_like_the_names_around_them() {
    let style = layout(
        "<names variable='author'><name form='short'/><label form='verb'/><substitute><names variable='editor'/>\
         <names variable='translator'><name and='symbol'/><substitute><names variable='composer'/></substitute></names>\
         <choose><if type='book'><group><names variable='director'/></group></if><else><names variable='director'/></else></choose>\
         </substitute></names><names variable='director'/>",
    )
    .unwrap();
    let forms: Vec<_> = style.names.iter().map(|n| n.options[0].form).collect();
    assert_eq!(
        forms,
        [
            Some(NameForm::Short),
            Some(NameForm::Short),
            None,
            None,
            Some(NameForm::Short),
            Some(NameForm::Short),
            None
        ]
    );
    let outer: Vec<_> = style.names.iter().map(|n| n.outer).collect();
    assert_eq!(
        outer,
        [None, Some(0), None, Some(3), Some(0), Some(0), None]
    );
    assert!(style.names[1].label_after.is_some() && style.names[2].label_after.is_none());
    assert_eq!(
        (style.names[1].first_variable, style.names[1].variable_count),
        (1, 1)
    );
    let ends: Vec<_> = style.nodes.iter().map(|n| (n.kind, n.end)).collect();
    assert_eq!(
        ends[..3],
        [
            (Kind::Names(0), 12),
            (Kind::Substitute, 12),
            (Kind::Names(1), 3)
        ]
    );
}

#[test]
fn only_blocks_of_an_entry_have_a_display() {
    let block = "<text value='x' display='block'/>";
    let content = format!(
        "{block}<choose><if type='book'><group display='indent'>{block}</group></if>\
         <else>{block}</else></choose><group>{block}</group>"
    );
    let xml = file("1.0", &format!("<macro name='m'>{block}</macro>"), block).replace(
        "</style>",
        &format!("<bibliography><layout>{content}</layout></bibliography></style>"),
    );
    let style = compile_file(&xml).unwrap();
    let displays = |nodes: Range<u32>| -> Vec<_> {
        let nodes = &style.nodes[nodes.start as usize..nodes.end as usize];
        nodes.iter().filter_map(|n| n.format.display).collect()
    };
    let layout = |section: &Section| section.layouts[0].nodes.clone();
    assert_eq!(displays(layout(&style.citation)), []);
    assert_eq!(displays(style.macros[0].nodes.clone().unwrap()), []);
    assert_eq!(
        displays(layout(style.bibliography.as_ref().unwrap())),
        [Display::Block, Display::Indent, Display::Block]
    );
}

#[test]
fn names_inherit_options_for_citations_and_bibliography() {
    let xml = file(
        "1.0",
        "<macro name='m'><names variable='author'><name et-al-min='9'/></names></macro>",
        "<text macro='m'/>",
    )
    .replace(
        "class='note'",
        "class='note' and='text' et-al-min='2' name-form='short'",
    )
    .replace("<citation>", "<citation and='symbol'>")
    .replace(
        "</style>",
        "<bibliography name-form='long'><layout/></bibliography></style>",
    );
    let options = compile_file(&xml).unwrap().names[0].options;
    assert_eq!(options.map(|o| o.and), [Some(And::Symbol), Some(And::Text)]);
    assert_eq!(
        options.map(|o| o.form),
        [Some(NameForm::Short), Some(NameForm::Long)]
    );
    assert_eq!(options.map(|o| o.et_al_min), [Some(9); 2]);
}

#[test]
fn reads_options_and_sort_keys() {
    let xml = file("1.0", "<macro name='m'><text value='x'/></macro>", "")
        .replace("class='note'", "class='note' page-range-format='chicago' initialize-with-hyphen='false' and='text'")
        .replace("<citation>", "<citation collapse='year' near-note-distance='3' et-al-min='4'><sort><key macro='m' names-min='2'/><key variable='issued' sort='descending'/></sort>")
        .replace("</style>", "<bibliography hanging-indent='true' entry-spacing='0' second-field-align='flush' subsequent-author-substitute=''><sort><key variable='smell'/></sort><layout/></bibliography></style>");
    let style = compile_file(&xml).unwrap();
    assert_eq!(
        style.options.page_range_format,
        Some(PageRangeFormat::Chicago)
    );
    assert!(!style.options.initialize_with_hyphen && style.name_options.and.is_some());
    assert_eq!(style.citation_options.collapse, Some(Collapse::Year));
    assert_eq!(style.citation_options.near_note_distance, 3);
    assert_eq!(style.citation.name_options.et_al_min, Some(4));
    let keys = &style.citation.sort;
    assert_eq!(
        [keys[0].by, keys[1].by],
        [SortBy::Macro(0), SortBy::Variable(Variable::Issued)]
    );
    assert_eq!(
        (keys[0].names_min, keys[0].descending, keys[1].descending),
        (Some(2), false, true)
    );
    assert_eq!(
        (
            style.hanging_indent(),
            style.entry_spacing(),
            style.line_spacing()
        ),
        (true, 0, 1)
    );
    assert_eq!(style.second_field_align(), Some(SecondFieldAlign::Flush));
    assert_eq!(
        style.bibliography_options.subsequent_author_substitute,
        Some(Sym::default())
    );
    assert_eq!(style.bibliography.unwrap().sort[0].by, SortBy::Unknown);
}

#[test]
fn compiles_dates() {
    let style = layout(
        "<date variable='issued' form='text' date-parts='year' suffix='.'/><date variable='accessed' delimiter='-'>\
         <date-part name='year' form='short'/><date-part name='day'/></date><date variable='title'><date-part name='day'/></date>",
    )
    .unwrap();
    assert_eq!(
        style.nodes[1].kind,
        Kind::Date {
            variable: Variable::Accessed,
            date: 1
        }
    );
    assert_eq!(
        (style.dates[0].form, style.dates[0].shown),
        (Some(DateForm::Text), DateParts::Year)
    );
    assert_eq!(
        (style.dates[1].first_part, style.dates[1].part_count),
        (0, 2)
    );
    assert_eq!(
        (style.nodes[2].kind, style.warnings().len()),
        (Kind::Unknown, 1)
    );
}

/// Compiles a CSL-M style with this layout.
fn csl_m(xml: &str) -> Result<Style> {
    compile_file(&file("1.1mlz1", "", xml))
}

#[test]
fn compiles_nested_conditions_of_csl_m() {
    let xml = "<choose><if><conditions match='any'><condition type='bill' country='at'/><condition match='none' has-day='issued' context='citation'/></conditions><text value='x'/></if></choose>";
    let style = csl_m(xml).unwrap();
    let Kind::Branch(Some(outer)) = style.nodes[1].kind else {
        panic!()
    };
    assert_eq!(
        outer,
        Condition {
            matches: Match::Any,
            first: 4,
            count: 2
        }
    );
    let nested = |matches, first| {
        Test::Nested(Condition {
            matches,
            first,
            count: 2,
        })
    };
    assert_eq!(
        style.tests[4..],
        [nested(Match::All, 0), nested(Match::None, 2)]
    );
    assert!(matches!(style.tests[0], Test::Country(s) if style.strings.get(s) == "at"));
    assert_eq!(
        style.tests[2..4],
        [
            Test::HasDay(Variable::Issued),
            Test::Context(Context::Citation)
        ]
    );
    assert!(layout(xml).is_err(), "plain CSL has no cs:conditions");
}

#[test]
fn plain_styles_do_not_know_the_tests_of_csl_m() {
    let xml = "<choose><if country='at'/></choose>";
    let plain = layout(xml).unwrap();
    assert_eq!(
        (&plain.tests[..], plain.warnings().len()),
        (&[Test::Never][..], 1)
    );
    assert!(csl_m(xml).unwrap().warnings().is_empty());
}

#[test]
fn compiles_institutions_of_csl_m() {
    let xml = "<names variable='authority'><name/><institution institution-parts='short-long' use-first='1' delimiter='|'>\
         <institution-part name='long' if-short='true' prefix='('/></institution></names>";
    let style = csl_m(xml).unwrap();
    assert_eq!(style.name_variables, [Variable::Authority]);
    let institution = &style.institutions[style.names[0].institution.unwrap() as usize];
    assert_eq!(
        (institution.parts, institution.use_first),
        (InstitutionParts::ShortLong, Some(1))
    );
    assert_eq!(style.strings.get(institution.long.prefix), "(");
    assert!(institution.long_if_short);
    assert!(layout(xml).is_err());
    assert_eq!(
        layout("<names variable='authority'/>")
            .unwrap()
            .warnings()
            .len(),
        1
    );
}

#[test]
fn allows_layouts_by_language_in_csl_m() {
    let german = "<layout locale='de fr'><text value='x'/></layout>";
    let compile = |version: &str, extra: &str| {
        compile_file(&file(version, "", "").replace("<layout", &format!("{extra}<layout")))
    };
    let style = compile("1.1mlz1", german).unwrap();
    let languages: Vec<_> = style.citation.layouts.iter().map(|l| l.languages).collect();
    assert_eq!(languages, [Some(0), None]);
    assert_eq!(style.locales(None), ["en-US", "de-DE", "fr-FR"]);
    assert!(compile("1.0", german).is_err());
    assert!(compile("1.1mlz1", "<layout/>").is_err());
    let unknown = compile("1.1mlz1", "<layout locale='German de'/>").unwrap();
    assert_eq!(unknown.warnings().len(), 1);
    let codes: Vec<String> = ('a'..='z').map(|c| format!("a{c} b{c} c{c}")).collect();
    let many = format!("<layout locale='{}'/>", codes.join(" "));
    assert!(compile("1.1mlz1", &many).is_err());
    let only_german = file("1.1mlz1", "", "").replace("<layout", "<layout locale='de'");
    assert!(compile_file(&only_german).is_err());
}

#[test]
fn keeps_rare_attributes_of_csl_m_apart() {
    let xml = "<text value='x'/><group no-repeat='title issued' require='comma-safe'><number variable='page' label-form='short' substring='-3'/></group>";
    let style = csl_m(xml).unwrap();
    let [(1, Extra::NoRepeat(list)), rest @ ..] = &style.extras[..] else {
        panic!("{:?}", style.extras)
    };
    assert_eq!(style.strings.get(*list), "title issued");
    let expected = [
        (1, Extra::Require(GroupTest::CommaSafe)),
        (2, Extra::LabelForm(TermForm::Short)),
        (2, Extra::Substring(-3)),
    ];
    assert_eq!(rest, expected);
    assert!(layout(xml).unwrap().extras.is_empty());
}

#[test]
fn reads_options_of_csl_m() {
    let xml = |version| {
        file(version, "", "").replace(
            "class=",
            "year-range-format='minimal' track-containers='chapter' class=",
        )
    };
    let options = compile_file(&xml("1.1mlz1")).unwrap().csl_m_options;
    assert_eq!(options.year_range_format, Some(PageRangeFormat::Minimal));
    assert!(
        options
            .track_containers
            .contains(crate::vocab::ItemType::Chapter)
    );
    assert!(
        compile_file(&xml("1.0"))
            .unwrap()
            .csl_m_options
            .year_range_format
            .is_none()
    );
}

#[test]
fn accepts_oddities_of_published_csl_m_files() {
    let second_if = "<choose><if type='map'/><if type='book'/></choose>";
    assert_eq!(csl_m(second_if).unwrap().warnings().len(), 1);
    assert!(layout(second_if).is_err());
    let module = |version| {
        let xml = file(version, "<macro name='juris-main'/>", "")
            .replace("</info>", "<law-module types='bill'/></info>");
        let (start, _) = xml.split_once("<citation>").unwrap();
        compile_file(&format!("{start}</style>"))
    };
    let style = module("1.1mlz1").unwrap();
    assert_eq!(style.strings.get(style.law_module.unwrap()), "bill");
    assert!(module("1.0").is_err());
}

#[test]
fn refuses_broken_conditions_of_csl_m() {
    for bad in [
        "",
        "<conditions/>",
        "<conditions><condition/></conditions>",
        "<conditions><text value='x'/></conditions>",
        "<text value='x'/>",
    ] {
        assert!(
            csl_m(&format!("<choose><if>{bad}</if></choose>")).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn refuses_broken_structure() {
    for bad in [
        "<text/>",
        "<text value='a' variable='title'/>",
        "<text value='a' font-style='slanted'/>",
        "<names/>",
        "<names variable='author'><text value='a'/></names>",
        "<names variable='author'><name><name-part/></name></names>",
        "<names variable='author'><et-al term='page'/></names>",
        "<date form='text'/>",
        "<date variable='issued'><date-part/></date>",
        "<number/>",
        "<layout/>",
        "<if type='book'/>",
        "<choose/>",
        "<choose><else/></choose>",
        "<choose><if/></choose>",
        "<choose><if type='book'/><else/><else/></choose>",
        "<choose><text value='a'/></choose>",
        "text",
    ] {
        assert_eq!(layout(bad).unwrap_err().kind(), ErrorKind::Invalid, "{bad}");
    }
    let good = file("1.0", "", "");
    for (from, to) in [
        ("1.0", "2.0"),
        ("class='note'", ""),
        ("<layout", "<sort><key/></sort><layout"),
        ("<layout", "<sort><key macro='m'/></sort><layout"),
        ("</citation>", "</citation><citation><layout/></citation>"),
        ("<citation>", "<macro/><citation>"),
    ] {
        assert!(compile_file(&good.replacen(from, to, 1)).is_err(), "{to}");
    }
}
