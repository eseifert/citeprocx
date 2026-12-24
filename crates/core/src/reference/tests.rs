use super::*;
use crate::ErrorKind;
use crate::date::RangeEnd;

fn parse(json: &str) -> Result<Vec<Reference>> {
    Reference::parse_all(json.as_bytes(), &Limits::default())
}

/// Reads a reference with these fields.
fn with(fields: &str) -> Reference {
    parse(&format!("[{{\"id\":1,{fields}}}]"))
        .unwrap()
        .remove(0)
}

fn text(reference: &Reference, variable: Variable) -> Option<&str> {
    match reference.field(variable)? {
        Field::Text(span) => Some(reference.get(*span)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn reads_text_and_numbers() {
    let r = with(
        r#""type":"book","title":"Größe \"x\"","volume":3,"DOI":"","edition":null,"made-up":{"a":[1]},"note":["x"]"#,
    );
    assert_eq!((r.id(), r.item_type), ("1", Some(ItemType::Book)));
    assert_eq!(text(&r, Variable::Title), Some("Größe \"x\""));
    assert_eq!(text(&r, Variable::Volume), Some("3"));
    assert_eq!(
        [Variable::Doi, Variable::Edition, Variable::Note].map(|v| r.field(v).is_none()),
        [true; 3]
    );
    assert_eq!(with(r#""type":"hologram""#).item_type, None);
}

#[test]
fn knows_the_other_names_of_variables() {
    let r =
        with(r#""shortTitle":"S","journalAbbreviation":"J","part":2,"event":"E","supplement":"4""#);
    assert_eq!(text(&r, Variable::TitleShort), Some("S"));
    assert_eq!(text(&r, Variable::ContainerTitleShort), Some("J"));
    assert_eq!(text(&r, Variable::PartNumber), Some("2"));
    assert_eq!(text(&r, Variable::EventTitle), Some("E"));
    assert_eq!(text(&r, Variable::SupplementNumber), Some("4"));
}

#[test]
fn the_last_of_equal_keys_counts() {
    assert_eq!(
        text(
            &with(r#""title":"a","volume":"1","title":"b""#),
            Variable::Title
        ),
        Some("b")
    );
}

#[test]
fn reads_names() {
    let r = with(
        r#""editor":[{"family":"X"}],"author":[{"family":"Gogh","given":"Vincent","non-dropping-particle":"van","suffix":"III","comma-suffix":true,"parse-names":"0"},{},5,{"family":""},{"literal":"UN","isInstitution":1,"extra":[]}]"#,
    );
    let Some(&Field::Names { first, count }) = r.field(Variable::Author) else {
        panic!()
    };
    let [gogh, un] = r.names(first, count) else {
        panic!()
    };
    let parts = [
        gogh.given,
        gogh.non_dropping_particle,
        gogh.family,
        gogh.suffix,
        gogh.literal,
    ];
    assert_eq!(
        parts.map(|p| r.get(p)),
        ["Vincent", "van", "Gogh", "III", ""]
    );
    assert_eq!(
        (gogh.comma_suffix, gogh.parse_names, gogh.is_institution),
        (true, Some(false), false)
    );
    assert_eq!(
        (r.get(un.literal), un.is_institution, un.parse_names),
        ("UN", true, None)
    );
    assert!(with(r#""author":[{}]"#).field(Variable::Author).is_none());
}

#[test]
fn reads_dates() {
    let date = |value: &str| {
        let r = with(&format!("\"issued\":{value}"));
        r.date(Variable::Issued)
            .map(|field| (field.date, r.get(field.literal).to_owned()))
    };
    let (range, _) = date(r#"{"date-parts":[[1999,2],[2000]],"circa":"1"}"#).unwrap();
    assert_eq!(
        (range.start.year, range.start.month, range.uncertain),
        (1999, 2, true)
    );
    assert!(matches!(range.end, RangeEnd::Date(end) if end.year == 2000));
    assert_eq!(
        date(r#"{"date-parts":[[2000]],"season":"3"}"#)
            .unwrap()
            .0
            .start
            .season,
        3
    );
    assert_eq!(
        date(r#"{"date-parts":[[2000,5]],"season":3}"#)
            .unwrap()
            .0
            .start
            .season,
        0
    );
    let season = |value: &str| date(value).map(|(date, name)| (date.start.season, name));
    for (value, expected) in [
        (
            r#"{"date-parts":[[2000]],"season":" Hilary "}"#,
            (5, "Hilary"),
        ),
        (r#"{"date-parts":[[2000,5]],"season":"Spring"}"#, (0, "")),
        (r#"{"date-parts":[[2000,14]],"season":"Spring"}"#, (2, "")),
        (r#"{"date-parts":[[2000]],"season":"7"}"#, (0, "")),
        (r#"{"date-parts":[[2000]],"season":" "}"#, (0, "")),
        (r#"{"season":"Spring","raw":"2000"}"#, (0, "")),
        (r#"{"season":"Spring","literal":"soon"}"#, (0, "soon")),
    ] {
        assert_eq!(
            season(value),
            Some((expected.0, expected.1.into())),
            "{value}"
        );
    }
    assert_eq!(season(r#"{"season":"Spring"}"#), None);
    assert_eq!(date(r#"{"raw":"2005-12-15"}"#).unwrap().0.start.day, 15);
    assert_eq!(date(r#""2005-12-15""#).unwrap().0.start.day, 15);
    assert_eq!(
        date(r#"{"date-parts":[[2000]],"raw":"1999"}"#)
            .unwrap()
            .0
            .start
            .year,
        2000
    );
    let (empty, literal) = date(r#"{"date-parts":[],"raw":"Bogus Date"}"#).unwrap();
    assert_eq!((empty, literal.as_str()), (Date::default(), "Bogus Date"));
    assert_eq!(date(r#"{"literal":"(in press)"}"#).unwrap().1, "(in press)");
    for nothing in [
        "{}",
        "2005",
        "[]",
        "null",
        r#"{"date-parts":[[""]]}"#,
        r#""""#,
    ] {
        assert_eq!(date(nothing), None, "{nothing}");
    }
}

#[test]
fn reads_translations_and_transliterations() {
    let r = with(
        r#""title":"民法","multi":{"main":{"title":"ja","volume":1},"_keys":{"title":{"ja-Latn":"Minpō","en":"Civil Code","fr":""},"x":{"en":"y"}},"_lsts":{"title":["en"]}},
        "author":[{"multi":{"main":"xx","_key":{"en":{"family":"Dropped"}}}},
                  {"family":"我妻","multi":{"main":"ja","_lst":["en"],"_key":{"en":{"family":"Wagatsuma","multi":{"_key":{}}},"fr":{},"de":3}}}]"#,
    );
    let variants = r.variants.as_deref().unwrap();
    let texts: Vec<_> = variants
        .texts
        .iter()
        .map(|v| (v.of, r.get(v.language), r.get(v.value)))
        .collect();
    assert_eq!(
        texts,
        [
            (Variable::Title, "ja-Latn", "Minpō"),
            (Variable::Title, "en", "Civil Code")
        ]
    );
    let [(Variable::Title, language)] = variants.text_languages[..] else {
        panic!()
    };
    assert_eq!(r.get(language), "ja");
    let names: Vec<_> = variants
        .names
        .iter()
        .map(|v| (v.of, r.get(v.language), r.get(v.value.family)))
        .collect();
    assert_eq!(names, [(0, "en", "Wagatsuma")]);
    let [(0, language)] = variants.name_languages[..] else {
        panic!()
    };
    assert_eq!(r.get(language), "ja");
    assert!(
        with(r#""title":"x","multi":{"_keys":{}}"#)
            .variants
            .is_none()
    );
}

#[test]
fn accepts_one_reference_or_a_list() {
    assert_eq!(parse(r#"{"id":"a"}"#).unwrap().len(), 1);
    assert_eq!(parse("[]").unwrap().len(), 0);
    let ids: Vec<_> = parse(r#"[{"id":"a"},{"id":7}]"#)
        .unwrap()
        .iter()
        .map(|r| r.id().to_owned())
        .collect();
    assert_eq!(ids, ["a", "7"]);
}

#[test]
fn refuses_unusable_input() {
    for bad in ["1", "[1]", "[{}]", r#"[{"title":"x"}]"#, r#"[{"id":null}]"#] {
        assert_eq!(parse(bad).unwrap_err().kind(), ErrorKind::Invalid, "{bad}");
    }
    assert_eq!(
        parse(r#"[{"id":1}] x"#).unwrap_err().kind(),
        ErrorKind::Syntax
    );
    let limits = Limits {
        references: 1,
        ..Limits::default()
    };
    let two = Reference::parse_all(br#"[{"id":1},{"id":2}]"#, &limits);
    assert_eq!(two.unwrap_err().kind(), ErrorKind::Limit);
}

#[test]
fn stays_small() {
    assert!(size_of::<Field>() <= 12);
    assert!(size_of::<Name>() <= 52);
}

#[test]
fn reads_fields_of_notes() {
    let r = with(
        r#""type":"book","title":"T","translator":[{"literal":"X"}],
        "note":"A text\ntype: song\ntranslator: Y\neditor: Doe || Jo\neditor: Group\nevent-date: 2004-10\ngenre: G\ntitle: U\ngenre: H\ndirector: ||""#,
    );
    assert_eq!(r.item_type, Some(ItemType::Song));
    assert_eq!(text(&r, Variable::Title), Some("T"));
    assert_eq!(text(&r, Variable::Genre), Some("G"));
    let rest = "A text\ntranslator: Y\ntitle: U\ngenre: H";
    assert_eq!(text(&r, Variable::Note), Some(rest));
    assert!(r.date(Variable::EventDate).is_some());
    let names = |variable| match r.field(variable) {
        Some(&Field::Names { first, count }) => r.names(first, count),
        _ => &[],
    };
    let show = |name: &Name| [name.family, name.given, name.literal].map(|part| r.get(part));
    let editors: Vec<_> = names(Variable::Editor).iter().map(show).collect();
    assert_eq!(editors, [["Doe", "Jo", ""], ["", "", "Group"]]);
    let translators: Vec<_> = names(Variable::Translator).iter().map(show).collect();
    assert_eq!(translators, [["", "", "X"]]);
    assert!(r.field(Variable::Director).is_none());
    let all_taken = with(r#""note":"genre: G""#);
    assert!(all_taken.field(Variable::Note).is_none());
}

#[test]
fn dates_of_notes_replace_others() {
    let year = |note: &str| {
        let r = with(&format!(
            r#""issued":{{"date-parts":[[2020,3,4]]}},"note":"{note}""#
        ));
        let date = *r.date(Variable::Issued).unwrap();
        (date.date.start.year, r.get(date.literal).to_owned())
    };
    assert_eq!(year("issued: 1999"), (1999, String::new()));
    assert_eq!(year("a {:issued: 1999} b"), (1999, String::new()));
    assert_eq!(year(r"issued: 1999\nissued: 1998"), (1998, String::new()));
    assert_eq!(year("issued:"), (2020, String::new()));
    assert_eq!(year("issued: in press").1, "in press");
}
