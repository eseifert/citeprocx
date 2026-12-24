use citeprocx::{Limits, Locale, StyleFile};

#[test]
fn all_files_can_be_used() {
    let languages: Vec<&str> = citeprocx_locales::available().collect();
    for lang in ["en-US", "de-AT", "sr-Cyrl-RS"] {
        assert!(languages.contains(&lang));
    }
    for lang in languages {
        let xml = citeprocx_locales::read(lang).unwrap();
        assert_eq!(
            Locale::parse(xml, &Limits::default()).unwrap().lang(),
            Some(lang)
        );
    }
    assert_eq!(citeprocx_locales::read("xx-XX"), None);
}

#[test]
fn for_style() {
    let style = br#"<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0">
      <info><id>a</id><title>A</title></info>
      <citation><layout><text term="and"/></layout></citation></style>"#;
    let StyleFile::Independent(style) = StyleFile::parse(style, &Limits::default()).unwrap() else {
        panic!("not a style of its own");
    };
    let locales = citeprocx_locales::for_style(&style, Some("de-AT"));
    let languages: Vec<_> = locales.iter().map(|locale| locale.lang()).collect();
    assert_eq!(languages, [Some("de-AT"), Some("de-DE"), Some("en-US")]);
    let again = citeprocx_locales::for_style(&style, Some("de-AT"));
    assert!(std::ptr::eq(locales[0], again[0]));
}
