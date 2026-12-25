use super::*;
use crate::error::Limits;
use crate::lang::Lang;
use crate::locale::Locale;
use crate::reference::Reference;
use crate::style::StyleFile;

#[test]
fn compares_plain_letters_like_the_collator() {
    // Each of these comes before the next one, so this covers all pairs.
    let letters = || " abcdefghijklmnopqrstuvwxyz".chars();
    let pairs =
        |a| std::iter::once(format!("{a}")).chain(letters().map(move |b| format!("{a}{b}")));
    let ordered: Vec<String> = letters().flat_map(pairs).collect();

    // Accents, digits, and characters that do not count or come in pairs.
    let parts = [
        "a", "B", "c", "h", "n", "o", "Z", " ", "1", "20", "-", "’", "\u{301}", "\u{30a}",
        "\u{ad}", "ö", "ß", "ñ", "l·", "我", "и",
    ];
    let mut state = 1_u32;
    let mut text = || -> String {
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as usize
        };
        (0..next() % 5)
            .map(|_| parts[next() % parts.len()])
            .collect()
    };
    let mixed: Vec<String> = (0..500).map(|_| text()).collect();

    for lang in PLAIN.into_iter().chain(["fr-CA", "zh-TW", "cs", "da"]) {
        let sorter = Sorter::new(lang);
        assert_eq!(sorter.is_plain, !["cs", "da"].contains(&lang));
        let collator = sorter.collator.as_ref().unwrap();
        for texts in ordered
            .windows(2)
            .chain(mixed.windows(2))
            .filter(|_| sorter.is_plain)
        {
            let (a, b) = (&texts[0], &texts[1]);
            if let Some(order) = compare_plain(a, b) {
                assert_eq!(order, collator.compare(a, b), "{lang}: {a:?} and {b:?}");
            }
        }
    }
    assert_eq!(compare_plain("Smith", "smythe"), Some(Ordering::Less));
    assert_eq!(compare_plain("Smith", "SMITH"), Some(Ordering::Equal));
    assert_eq!(compare_plain("Smith 2", "Smith 10"), None);
    assert!(!Sorter::new("de-u-co-phonebk").is_plain);
}

/// Sorts references by keys and returns their ids.
fn sort(options: &str, macros: &str, keys: &str, references: &str) -> String {
    let limits = Limits::default();
    let style = format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='1.0' {options}>\
         <info><title>T</title><id>i</id></info>{macros}\
         <citation><layout/></citation>\
         <bibliography><sort>{keys}</sort><layout/></bibliography></style>"
    );
    let Ok(StyleFile::Independent(style)) = StyleFile::parse(style.as_bytes(), &limits) else {
        panic!("bad style");
    };
    let setup = Setup::new(
        &style,
        &Lang::default(),
        |_| Locale::default(),
        limits.clone(),
    );
    let references = Reference::parse_all(references.as_bytes(), &limits).unwrap();
    let section = style.bibliography.as_ref().unwrap();
    let (mut memory, mut out) = (Memory::default(), Buffer::default());
    let mut keyed: Vec<_> = (1..)
        .zip(&references)
        .map(|(number, reference)| {
            let item = Item::new(reference);
            // One after the other, as if each were only needed later.
            let mut keys = Keys::default();
            for count in 1..=section.sort.len() {
                keys.add(count, &setup, section, &item, &mut memory, &mut out)
                    .unwrap();
                assert_eq!(keys.count(), count);
            }
            (keys, number, reference.id())
        })
        .collect();
    let sorter = Sorter::new("en-US");
    keyed.sort_by(|a, b| sorter.compare(&section.sort, (&a.0, a.1), (&b.0, b.1)));
    let ids: Vec<&str> = keyed.iter().map(|(_, _, id)| *id).collect();
    ids.join(" ")
}

fn by_title(titles: &[&str]) -> String {
    let items: Vec<String> = (0..)
        .zip(titles)
        .map(|(i, title)| format!(r#"{{"id": {i}, "title": {title:?}}}"#))
        .collect();
    let json = format!("[{}]", items.join(","));
    sort("", "", "<key variable='title'/>", &json)
}

#[test]
fn ignores_case_accents_markup_and_punctuation() {
    assert_eq!(by_title(&["b", "B", "á", "A", "ab"]), "2 3 4 0 1");
    assert_eq!(by_title(&["<b>c</b>", "\"B\"", "(a)"]), "2 1 0");
    assert_eq!(by_title(&["ab", "a b", "a, b", "a.b"]), "1 2 0 3");
    assert_eq!(by_title(&["b", "...", "", "a"]), "1 3 0 2");
    // The second one has no-break spaces.
    let json = r#"[{"id": 0, "title": "b"}, {"id": 1, "title": "«\u00a0c\u00a0»"},
        {"id": 2, "title": "« a »"}]"#;
    assert_eq!(sort("", "", "<key variable='title'/>", json), "2 0 1");
}

#[test]
fn compares_digits_as_numbers() {
    assert_eq!(by_title(&["A 10", "A 9", "A 1-3", "A 2"]), "2 3 1 0");
}

#[test]
fn uses_the_order_of_the_language() {
    let limits = Limits::default();
    let json = r#"[{"id": 1, "title": "Ö"}, {"id": 2, "title": "Z"}]"#;
    let references = Reference::parse_all(json.as_bytes(), &limits).unwrap();
    let keys = |i: usize| Keys {
        text: references[i]
            .get(match references[i].field(Variable::Title) {
                Some(Field::Text(span)) => *span,
                _ => panic!("no title"),
            })
            .into(),
        ends: [2 - i as u32].into(),
    };
    let key = SortKey {
        by: SortBy::Variable(Variable::Title),
        descending: false,
        names_min: None,
        names_use_first: None,
        names_use_last: None,
    };
    let compare = |lang| Sorter::new(lang).compare(&[key], (&keys(0), 0), (&keys(1), 0));
    assert_eq!(compare("de-DE"), Ordering::Less);
    assert_eq!(compare("sv-SE"), Ordering::Greater);
    assert_eq!(compare("?"), Ordering::Less);
}

#[test]
fn references_without_a_value_come_last() {
    let json = r#"[{"id": 1}, {"id": 2, "title": "a"}, {"id": 3, "title": "b"}]"#;
    assert_eq!(sort("", "", "<key variable='title'/>", json), "2 3 1");
    let descending = "<key variable='title' sort='descending'/>";
    assert_eq!(sort("", "", descending, json), "3 2 1");
    let number = "<key variable='citation-number' sort='descending'/>";
    assert_eq!(sort("", "", number, json), "3 2 1");
}

#[test]
fn sorts_dates() {
    let json = r#"[
        {"id": "ad", "issued": {"date-parts": [[50]]}},
        {"id": "day", "issued": {"date-parts": [[2000, 5, 3]]}},
        {"id": "range", "issued": {"date-parts": [[2000, 5], [2001, 5]]}},
        {"id": "month", "issued": {"date-parts": [[2000, 5]]}},
        {"id": "open", "issued": {"date-parts": [[2000, 5], [0]]}},
        {"id": "bc", "issued": {"date-parts": [[-100]]}},
        {"id": "none"}]"#;
    let sorted = "bc ad month range open day none";
    assert_eq!(sort("", "", "<key variable='issued'/>", json), sorted);
    // The macro shows no days, and its affixes do not matter.
    let date = "<macro name='m'><date variable='issued'><date-part name='month' suffix='/'/>\
                <date-part name='year'/></date></macro>";
    let sorted = "bc ad day month range open none";
    assert_eq!(sort("", date, "<key macro='m'/>", json), sorted);
}

#[test]
fn ignores_texts_of_the_style_in_front_of_a_date() {
    let json = r#"[
        {"id": "2005", "issued": {"date-parts": [[2005]]}},
        {"id": "circa", "issued": {"date-parts": [[1999]], "circa": true}},
        {"id": "1990", "issued": {"date-parts": [[1990]]}}]"#;
    let key = |before: &str| {
        let macros = format!(
            "<macro name='m'><group delimiter=' '>\
             <choose><if is-uncertain-date='issued'>{before}</if></choose>\
             <date variable='issued'><date-part name='year'/></date></group></macro>"
        );
        sort("", &macros, "<key macro='m'/>", json)
    };
    assert_eq!(key("<text value='c.' suffix=' '/>"), "1990 circa 2005");
    assert_eq!(
        key("<text value='['/><group><text value='0'/></group>"),
        "1990 circa 2005"
    );
    assert_eq!(
        key("<group prefix='or '><text value='c.' suffix=' or '/></group>"),
        "1990 circa 2005"
    );
    // The text of a reference counts, and so does what the style adds to it.
    let json = json.replace("[[1999]], \"circa\": true}", "[[1999]]}, \"genre\": \"x\"");
    let macros = "<macro name='m'><text value='a'/><text variable='genre'/>\
                  <date variable='issued'><date-part name='year'/></date></macro>";
    assert_eq!(
        sort("", macros, "<key macro='m'/>", &json),
        "1990 2005 circa"
    );
}

#[test]
fn texts_instead_of_dates_count_with_their_year() {
    let json = r#"[
        {"id": "press", "issued": {"literal": "in press"}},
        {"id": "new", "issued": {"date-parts": [[2001]]}},
        {"id": "early", "issued": {"literal": "early 1996"}},
        {"id": "none"},
        {"id": "old", "issued": {"date-parts": [[1990]]}}]"#;
    let macros = "<macro name='m'><date variable='issued'><date-part name='year'/></date></macro>";
    for key in ["variable='issued'", "macro='m'"] {
        let sorted = |by| sort("", macros, &format!("<key {key} sort='{by}'/>"), json);
        assert_eq!(sorted("ascending"), "old early new press none");
        assert_eq!(sorted("descending"), "new early old press none");
    }
}

#[test]
fn a_date_does_not_belong_to_the_word_in_front_of_it() {
    let json = r#"[
        {"id": "two", "author": [{"family": "Roe"}, {"family": "Doe"}], "issued": {"date-parts": [[1990]]}},
        {"id": "one", "author": [{"family": "Roe"}], "issued": {"date-parts": [[2005]]}}]"#;
    let macros = "<macro name='m'><names variable='author'><name delimiter=' '/></names>\
                  <text macro='date' prefix=', '/></macro>\
                  <macro name='date'><date variable='issued'><date-part name='year'/></date></macro>";
    assert_eq!(sort("", macros, "<key macro='m'/>", json), "one two");
}

#[test]
fn sorts_names() {
    let json = r#"[
        {"id": "zorn", "author": [{"family": "Zorn", "given": "A"}]},
        {"id": "gogh", "author": [{"family": "van Gogh", "given": "V"}]},
        {"id": "three", "author": [{"family": "Hals"}, {"family": "B"}, {"family": "C"}]},
        {"id": "two", "author": [{"family": "Hals"}, {"family": "A"}]},
        {"id": "editor", "editor": [{"family": "Hals"}]}]"#;
    let author = "<key variable='author'/>";
    assert_eq!(sort("", "", author, json), "gogh two three zorn editor");
    let never = "demote-non-dropping-particle='never'";
    assert_eq!(sort(never, "", author, json), "two three gogh zorn editor");

    let particles = r#"[
        {"id": "de", "author": [{"family": "de Aa"}]},
        {"id": "d", "author": [{"family": "d'Zz"}]}]"#;
    assert_eq!(sort(never, "", author, particles), "d de");

    let names = "<macro name='m'><names variable='author'><name FORM and='text'/>\
                 <label prefix='A'/><substitute><names variable='editor'/></substitute>\
                 </names></macro>";
    let long = names.replace("FORM", "");
    let key = "<key macro='m'/>";
    assert_eq!(sort("", &long, key, json), "gogh editor two three zorn");
    // Without the other names, three of them are equal.
    let first = "<key macro='m' names-min='1' names-use-first='1'/>";
    let short = names.replace("FORM", "form='short'");
    assert_eq!(sort("", &short, first, json), "gogh three two editor zorn");
    let count = names.replace("FORM", "form='count'");
    assert_eq!(sort("", &count, key, json), "zorn gogh editor two three");
    let none = json.replace("editor\": [", "translator\": [");
    assert_eq!(sort("", &count, key, &none), "editor zorn gogh two three");
}

#[test]
fn a_macro_without_values_is_an_empty_key() {
    let json = r#"[{"id": "none"}, {"id": "b", "title": "B"}, {"id": "a", "title": "A"}]"#;
    let sorted = |content: &str| {
        let macros = format!("<macro name='m'>{content}</macro>");
        let key = |order: &str| format!("<key macro='m' sort='{order}'/>");
        let up = sort("", &macros, &key("ascending"), json);
        (up, sort("", &macros, &key("descending"), json))
    };
    let title = "<text variable='title'/>";
    let last = ("a b none".to_owned(), "b a none".to_owned());
    assert_eq!(sorted(title), last);
    assert_eq!(sorted(&format!("{title}<text value='!z'/>")), last);
    // A condition asks for no value, so this text is shown.
    let other =
        format!("<choose><if variable='title'>{title}</if><else><text value='0'/></else></choose>");
    let shown = ("none a b".to_owned(), "b a none".to_owned());
    assert_eq!(sorted(&other), shown);
}
