//! These tests call the functions as a C program would. They also run under
//! Miri, which finds memory errors, so they are small.

use std::ffi::c_char;
use std::ptr::{null, null_mut};

use super::*;

const STYLE: &str = r#"<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0" default-locale="de">
<info><id>http://example.org/a</id><title>A</title></info>
<citation><layout delimiter="; "><names variable="author"/><text variable="title" prefix=" " font-style="italic"/><text variable="locator" prefix=" "/></layout></citation>
<bibliography><sort><key variable="title"/></sort><layout><names variable="author"/><text variable="title" prefix=" "/><date variable="issued" form="numeric" prefix=" "/></layout></bibliography>
</style>"#;

const DEPENDENT: &str = r#"<style xmlns="http://purl.org/net/xbiblio/csl" version="1.0"><info><id>b</id><title>B</title><link rel="independent-parent" href="http://example.org/a"/></info></style>"#;

const LOCALE: &str = r#"<locale xmlns="http://purl.org/net/xbiblio/csl" version="1.0" xml:lang="de-DE"><date form="numeric"><date-part name="day" suffix="."/><date-part name="month" form="numeric" suffix="."/><date-part name="year"/></date><terms><term name="open-quote">„</term><term name="close-quote">“</term></terms></locale>"#;

fn c(text: &str) -> (*const c_char, usize) {
    (text.as_ptr().cast(), text.len())
}

/// Copies a text that belongs to a handle.
fn read(get: impl FnOnce(*mut usize) -> *const c_char) -> Option<String> {
    let mut length = usize::MAX;
    let data = get(&raw mut length);
    if data.is_null() {
        assert_eq!(length, 0);
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length) };
    Some(str::from_utf8(bytes).unwrap().to_owned())
}

fn list(texts: *const cpx_texts) -> Vec<String> {
    let count = unsafe { cpx_texts_count(texts) };
    let get = |i| read(|length| unsafe { cpx_texts_get(texts, i, length) }).unwrap();
    assert_eq!(read(|l| unsafe { cpx_texts_get(texts, count, l) }), None);
    (0..count).map(get).collect()
}

fn owned(texts: *mut cpx_texts) -> Vec<String> {
    let all = list(texts);
    unsafe { cpx_texts_free(texts) };
    all
}

/// Calls a function that must succeed.
#[track_caller]
fn ok(call: impl FnOnce(*mut *mut cpx_error) -> cpx_status) {
    let mut error = null_mut();
    let status = call(&raw mut error);
    let message = read(|length| unsafe { cpx_error_message(error, length) });
    assert_eq!((status, message), (CPX_OK, None));
}

/// Calls a function that must fail, and returns the message.
#[track_caller]
fn fails(status: cpx_status, call: impl FnOnce(*mut *mut cpx_error) -> cpx_status) -> String {
    let mut error = null_mut();
    assert_eq!(call(&raw mut error), status);
    assert_eq!(unsafe { cpx_error_status(error) }, status);
    let message = read(|length| unsafe { cpx_error_message(error, length) });
    unsafe { cpx_error_free(error) };
    message.unwrap()
}

fn style(xml: &str) -> *mut cpx_style {
    let (mut style, (data, length)) = (null_mut(), c(xml));
    ok(|e| unsafe { cpx_style_parse(data, length, null(), &raw mut style, e) });
    style
}

fn locale() -> *mut cpx_locale {
    let (mut locale, (data, length)) = (null_mut(), c(LOCALE));
    ok(|e| unsafe { cpx_locale_parse(data, length, null(), &raw mut locale, e) });
    locale
}

#[test]
fn versions() {
    assert_eq!(cpx_abi_version(), CPX_ABI_VERSION);
    let version = cpx_version();
    let parts = [version >> 16, version >> 8 & 0xff, version & 0xff];
    assert_eq!(
        parts.map(|p| p.to_string()).join("."),
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn threads() {
    fn shared<T: Send + Sync>() {}
    shared::<cpx_style>();
    shared::<cpx_locale>();
    shared::<cpx_references>();
    shared::<cpx_reference>();
    shared::<cpx_citation>();
    shared::<cpx_limits>();
    shared::<cpx_texts>();
    shared::<cpx_error>();
}

#[test]
fn reads_locales() {
    let good = locale();
    let lang = read(|length| unsafe { cpx_locale_lang(good, length) });
    assert_eq!(lang.as_deref(), Some("de-DE"));
    unsafe { cpx_locale_free(good) };

    let (mut locale, (data, length)) = (null_mut(), c("<locale"));
    let mut error = null_mut();
    let status = unsafe { cpx_locale_parse(data, length, null(), &raw mut locale, &raw mut error) };
    assert_eq!(status, CPX_ERROR_SYNTAX);
    assert!(locale.is_null());
    let mut offset = usize::MAX;
    assert!(unsafe { cpx_error_offset(error, &raw mut offset) });
    assert!(offset <= length);
    unsafe { cpx_error_free(error) };
}

#[test]
fn describes_styles() {
    let (a, b) = (style(STYLE), style(DEPENDENT));
    let ask = |f: unsafe extern "C" fn(*const cpx_style, *mut usize) -> *const c_char| {
        [a, b].map(|style| read(|length| unsafe { f(style, length) }))
    };
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(ask(cpx_style_id), [some("http://example.org/a"), some("b")]);
    assert_eq!(ask(cpx_style_title), [some("A"), some("B")]);
    assert_eq!(ask(cpx_style_parent), [None, some("http://example.org/a")]);
    assert_eq!(ask(cpx_style_default_locale), [some("de"), None]);
    assert!(unsafe { cpx_style_uses_notes(a) && cpx_style_has_bibliography(a) });
    assert!(!unsafe { cpx_style_uses_notes(b) || cpx_style_has_bibliography(null()) });

    let mut texts = null_mut();
    ok(|e| unsafe { cpx_style_locales(a, null(), 0, &raw mut texts, e) });
    assert_eq!(owned(texts).first().map(String::as_str), Some("de-DE"));
    ok(|e| unsafe { cpx_style_warnings(a, &raw mut texts, e) });
    assert!(owned(texts).is_empty());
    let message = fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_style_locales(b, null(), 0, &raw mut texts, e)
    });
    assert!(message.contains("http://example.org/a"), "{message}");
    assert!(texts.is_null());
    unsafe { cpx_style_free(a) };
    unsafe { cpx_style_free(b) };
}

#[test]
fn explains_errors() {
    let parse = |xml: &[u8], limits: *const cpx_limits| {
        let (mut style, mut error, mut offset) = (null_mut(), null_mut(), usize::MAX);
        let data = xml.as_ptr().cast();
        let (style, error) = (&raw mut style, &raw mut error);
        let status = unsafe { cpx_style_parse(data, xml.len(), limits, style, error) };
        assert!(unsafe { *style }.is_null());
        assert_eq!(unsafe { cpx_error_status(*error) }, status);
        let has_offset = unsafe { cpx_error_offset(*error, &raw mut offset) };
        unsafe { cpx_error_free(*error) };
        (status, has_offset.then_some(offset))
    };
    assert_eq!(parse(b"<style", null()).0, CPX_ERROR_SYNTAX);
    assert_eq!(parse(b"<other/>", null()).0, CPX_ERROR_INVALID);
    let limits = cpx_limits_new();
    ok(|e| unsafe { cpx_limits_set(limits, CPX_LIMIT_XML_BYTES, 10, e) });
    assert_eq!(unsafe { cpx_limits_get(limits, CPX_LIMIT_XML_BYTES) }, 10);
    assert!(unsafe { cpx_limits_get(null(), CPX_LIMIT_XML_BYTES) } > 10);
    assert_eq!(unsafe { cpx_limits_get(limits, -1) }, 0);
    fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_limits_set(limits, 99, 1, e)
    });
    assert_eq!(parse(STYLE.as_bytes(), limits).0, CPX_ERROR_LIMIT);
    unsafe { cpx_limits_free(limits) };

    // The caller need not take the error.
    let mut style = null_mut();
    let status = unsafe { cpx_style_parse(null(), 1, null(), &raw mut style, null_mut()) };
    assert_eq!(status, CPX_ERROR_ARGUMENT);
}

#[test]
fn accepts_null_handles() {
    unsafe {
        cpx_error_free(null_mut());
        cpx_limits_free(null_mut());
        cpx_style_free(null_mut());
        cpx_locale_free(null_mut());
        cpx_references_free(null_mut());
        cpx_reference_free(null_mut());
        cpx_citation_free(null_mut());
        cpx_texts_free(null_mut());
        assert!(cpx_texts_offsets(null()).is_null());
    }
}

#[test]
fn limits_the_number_of_references() {
    let limits = cpx_limits_new();
    ok(|e| unsafe { cpx_limits_set(limits, CPX_LIMIT_REFERENCES, 1, e) });
    let references = unsafe { cpx_references_new(limits) };
    unsafe { cpx_limits_free(limits) };
    let (mut reference, id, kind) = (null_mut(), c("x"), c("book"));
    ok(|e| unsafe { cpx_reference_new(id.0, id.1, kind.0, kind.1, &raw mut reference, e) });
    ok(|e| unsafe { cpx_references_add(references, reference, e) });
    fails(CPX_ERROR_LIMIT, |e| unsafe {
        cpx_references_add(references, reference, e)
    });
    unsafe { cpx_reference_free(reference) };
    unsafe { cpx_references_free(references) };
}
