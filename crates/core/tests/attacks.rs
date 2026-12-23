//! Input that is made to exhaust memory, time or the stack.
//!
//! Each test runs on a small stack, so that recursion over the input would
//! crash. A compiler step that is not close to linear would take minutes.

use citeprocx::{Error, ErrorKind, Limits, Locale, Reference, StyleFile};

fn on_small_stack<T: Send + 'static>(run: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new().stack_size(256 * 1024);
    thread.spawn(run).unwrap().join().unwrap()
}

/// Compiles a style and returns the number of warnings.
fn compile(xml: String) -> Result<usize, Error> {
    on_small_stack(move || {
        let file = StyleFile::parse(xml.as_bytes(), &Limits::default())?;
        Ok(match file {
            StyleFile::Independent(style) => style.warnings().len(),
            StyleFile::Dependent(_) => 0,
        })
    })
}

fn style(version: &str, macros: &str, layout: &str) -> String {
    format!(
        "<style xmlns='http://purl.org/net/xbiblio/csl' class='note' version='{version}'>\
         <info><title>t</title><id>t</id></info>{macros}\
         <citation><layout>{layout}</layout></citation></style>"
    )
}

fn kind<T>(result: Result<T, Error>) -> Option<ErrorKind> {
    result.err().map(|e| e.kind())
}

fn references(json: String) -> Result<usize, Error> {
    on_small_stack(move || {
        Reference::parse_all(json.as_bytes(), &Limits::default()).map(|r| r.len())
    })
}

#[test]
fn entities_are_not_expanded() {
    let laughs = "<!DOCTYPE style [<!ENTITY a 'ha'><!ENTITY b '&a;&a;&a;&a;'>]>";
    let external = "<!DOCTYPE style [<!ENTITY a SYSTEM 'file:///etc/passwd'>]>";
    for doctype in [laughs, external] {
        let xml = format!("{doctype}{}", style("1.0", "", "<text value='&b;'/>"));
        assert!(compile(xml.clone()).is_err());
        assert!(Locale::parse(xml.as_bytes(), &Limits::default()).is_err());
    }
    assert!(compile(style("1.0", "", "<text value='&b;'/>")).is_err());
}

#[test]
fn deep_nesting_is_refused() {
    for (open, close) in [
        ("<group>", "</group>"),
        ("<choose><if type='book'>", "</if></choose>"),
    ] {
        let nested = |depth: usize| {
            style(
                "1.0",
                "",
                &format!(
                    "{}<text value='x'/>{}",
                    open.repeat(depth),
                    close.repeat(depth)
                ),
            )
        };
        assert_eq!(
            kind(compile(nested(100_000))),
            Some(ErrorKind::Limit),
            "{open}"
        );
    }
    let nested = format!("[{{\"id\":1,\"x\":{}", "{\"x\":".repeat(1_000_000));
    assert_eq!(kind(references(nested)), Some(ErrorKind::Limit));
}

#[test]
fn macros_cannot_multiply_the_work_of_the_compiler() {
    // Rendered in full, this would be 2^60 elements.
    let mut macros: String = (0..60)
        .map(|i| {
            format!(
                "<macro name='m{i}'><text macro='m{0}'/><text macro='m{0}'/></macro>",
                i + 1
            )
        })
        .collect();
    macros += "<macro name='m60'><text value='x'/></macro>";
    assert_eq!(compile(style("1.0", &macros, "<text macro='m0'/>")), Ok(0));
}

#[test]
fn chains_and_circles_of_macros_are_refused() {
    let chain: String = (0..10_000)
        .map(|i| format!("<macro name='m{i}'><text macro='m{}'/></macro>", i + 1))
        .collect();
    let end = "<macro name='m10000'/>";
    assert_eq!(
        kind(compile(style("1.0", &format!("{chain}{end}"), ""))),
        Some(ErrorKind::Limit)
    );
    let circle = format!("{chain}<macro name='m10000'><text macro='m0'/></macro>");
    assert!(compile(style("1.0", &circle, "")).is_err());
    assert!(compile(style("1.1mlz1", &circle, "")).is_err());
}

#[test]
fn many_names_do_not_slow_down_lookups() {
    // Undefined and repeated macros are only warnings in CSL-M.
    let calls: String = (0..40_000)
        .map(|i| format!("<text macro='u{i}'/>"))
        .collect();
    let macros: String = (0..40_000)
        .map(|i| format!("<macro name='m{}'/>", i / 2))
        .collect();
    assert_eq!(compile(style("1.1mlz1", &macros, &calls)), Ok(100));
}

#[test]
fn sizes_are_limited() {
    let elements = "<text value='x'/>".repeat(100_001);
    assert_eq!(
        kind(compile(style("1.0", "", &elements))),
        Some(ErrorKind::Limit)
    );
    let large = " ".repeat(4 * 1024 * 1024 + 1);
    assert_eq!(kind(compile(large)), Some(ErrorKind::Limit));
    let attributes: String = (0..1000).map(|i| format!(" a{i}='x'")).collect();
    assert!(compile(style("1.0", "", &format!("<text value='x'{attributes}/>"))).is_err());
    let many = format!("[{}{{\"id\":1}}]", "{\"id\":1},".repeat(250_000));
    assert_eq!(kind(references(many)), Some(ErrorKind::Limit));
}

#[test]
fn one_reference_may_have_many_parts() {
    let names =
        "{\"family\":\"x\",\"multi\":{\"_key\":{\"en\":{\"family\":\"y\"}}}},".repeat(50_000);
    let titles: String = (0..50_000).map(|i| format!("\"title\":\"{i}\",")).collect();
    let json = format!("{{{titles}\"author\":[{names}{{}}],\"id\":1}}");
    assert_eq!(references(json), Ok(1));
}

#[test]
fn locale_codes_are_safe_file_names() {
    for code in [
        "../../etc/passwd",
        "de/../x",
        "en\0",
        "C:\\x",
        "",
        "-",
        "de-",
    ] {
        let xml = style("1.0", "", "");
        let Ok(StyleFile::Independent(style)) =
            StyleFile::parse(xml.as_bytes(), &Limits::default())
        else {
            panic!()
        };
        for code in style.locales(Some(code)) {
            assert!(
                code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
                "{code:?}"
            );
        }
    }
}
