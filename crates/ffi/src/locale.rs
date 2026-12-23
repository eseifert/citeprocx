use std::ffi::c_char;

use citeprocx::Locale;

use crate::boundary::{Out, array, bytes, free, give, guard, handle};
use crate::error::{Failure, cpx_error, cpx_status};
use crate::limits::{cpx_limits, limits_of};

/// The terms, dates and punctuation of a language. It never changes, so any
/// number of threads can use one at the same time.
pub struct cpx_locale {
    pub(crate) locale: Locale,
}

/// Reads an array of locales.
///
/// # Safety
///
/// `locales` must point to `count` locales that are not freed during `'a`.
pub(crate) unsafe fn locales_of<'a>(
    locales: *const *const cpx_locale,
    count: usize,
) -> Result<Vec<&'a Locale>, Failure> {
    // SAFETY: the caller guarantees it for the array and all of its items.
    unsafe {
        let locales = array(locales, count)?.iter();
        locales.map(|locale| Ok(&handle(*locale)?.locale)).collect()
    }
}

/// Reads a locale file. `limits` can be null for the defaults.
///
/// # Safety
///
/// `xml` must point to `length` bytes, `limits` must be null or limits that were
/// not freed, `locale` must be valid for writing, and `error` null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_locale_parse(
    xml: *const c_char,
    length: usize,
    limits: *const cpx_limits,
    locale: *mut *mut cpx_locale,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(locale)?;
            let locale = Locale::parse(bytes(xml, length)?, &limits_of(limits))?;
            out.set(cpx_locale { locale });
            Ok(())
        })
    }
}

/// Returns the language, such as `de-AT`, or null if the file has none. It
/// belongs to the locale.
///
/// # Safety
///
/// `locale` must be null or a locale that was not freed, and `length` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_locale_lang(
    locale: *const cpx_locale,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe { give(locale.as_ref().and_then(|l| l.locale.lang()), length) }
}

/// Frees a locale. Documents that were made with it do not need it any more.
/// Null is ignored.
///
/// # Safety
///
/// `locale` must be null or a locale that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_locale_free(locale: *mut cpx_locale) {
    // SAFETY: the caller guarantees it.
    unsafe { free(locale) };
}
