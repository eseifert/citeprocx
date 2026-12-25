use citeprocx::{Limits, StyleFile};
use citeprocx_styles::{available, find, read};

#[test]
fn journal_and_former_name() {
    // It uses APA, which the small selection contains as well.
    let journal = find("journal-of-applied-psychology").unwrap();
    assert_eq!(journal.title, "Journal of Applied Psychology");
    assert_eq!(journal.parent, Some("apa"));
    assert_eq!(journal.lang, Some("en-US"));
    assert_eq!(journal.citation_format, "author-date");
    assert_eq!(journal.fields().collect::<Vec<_>>(), ["psychology"]);
    assert_eq!(read(journal.name), read("apa"));
    // The name before the 18th edition.
    let chicago = find("chicago-note-bibliography").unwrap();
    assert_eq!(find(chicago.name), Ok(chicago));
    assert_eq!(chicago.parent, None);
}

#[test]
fn unknown_names() {
    for name in ["", "APA", "../data/index", "apa\tAPA", "zzz"] {
        assert!(find(name).is_err() && read(name).is_err(), "{name}");
    }
    let message = find("zzz").unwrap_err().to_string();
    assert!(message.starts_with("there is no style \"zzz\""));
    assert_eq!(
        message.contains("feature `all`"),
        cfg!(not(feature = "all"))
    );
}

#[test]
fn all_styles_can_be_used() {
    let names: Vec<_> = available().collect();
    assert_eq!(names.len() > 10_000, cfg!(feature = "all"));
    assert!(names.is_sorted());
    for name in names {
        let info = find(name).unwrap();
        assert_eq!(info.name, name);
        if let Some(parent) = info.parent {
            assert_eq!(find(parent).unwrap().parent, None);
            continue;
        }
        let file = StyleFile::parse(&read(name).unwrap(), &Limits::default());
        let StyleFile::Independent(style) = file.unwrap() else {
            panic!("{name} has a parent");
        };
        assert_eq!(style.title(), info.title);
    }
}
