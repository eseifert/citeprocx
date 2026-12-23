//! These tests call the functions as a C program would. They also run under
//! Miri, which finds memory errors, so they are small.

use std::ffi::c_char;
use std::ptr::{null, null_mut};

use super::*;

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

/// Calls a function that must succeed.
#[track_caller]
fn ok(call: impl FnOnce(*mut *mut cpx_error) -> cpx_status) {
    let mut error = null_mut();
    let status = call(&raw mut error);
    let message = read(|length| unsafe { cpx_error_message(error, length) });
    assert_eq!((status, message), (CPX_OK, None));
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
    shared::<cpx_locale>();
    shared::<cpx_limits>();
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
fn accepts_null_handles() {
    unsafe {
        cpx_error_free(null_mut());
        cpx_limits_free(null_mut());
        cpx_locale_free(null_mut());
    }
}
