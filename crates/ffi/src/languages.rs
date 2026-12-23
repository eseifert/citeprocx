use std::ffi::c_char;

use citeprocx::{Multilingual, Version, Versions};

use crate::boundary::{free, guard, handle_mut, text};
use crate::error::{Failure, cpx_error, cpx_status};

/// What a document shows of fields that the data has in several languages, as in
/// the `multi` objects of Jurism. By default this is the original.
pub struct cpx_languages {
    pub(crate) languages: Multilingual,
}

/// The field itself.
pub const CPX_VERSION_ORIGINAL: i32 = 0;
/// The first transliteration that was added and that the field has.
pub const CPX_VERSION_TRANSLITERATION: i32 = 1;
/// The first translation that was added and that the field has.
pub const CPX_VERSION_TRANSLATION: i32 = 2;
/// Only for `cpx_languages_add`: the version by which references are sorted
/// instead of the original.
pub const CPX_VERSION_SORTING: i32 = 3;

/// Names of persons.
pub const CPX_FIELDS_PERSONS: i32 = 0;
/// Names of institutions.
pub const CPX_FIELDS_INSTITUTIONS: i32 = 1;
/// Titles of works, series and events, and genres and media.
pub const CPX_FIELDS_TITLES: i32 = 2;
/// Titles of journals and other containers, and names of archives.
pub const CPX_FIELDS_JOURNALS: i32 = 3;
/// Names of publishers.
pub const CPX_FIELDS_PUBLISHERS: i32 = 4;
/// Places of publishers, events and archives, and jurisdictions.
pub const CPX_FIELDS_PLACES: i32 = 5;

fn versions(languages: &mut Multilingual, fields: i32) -> Result<&mut Versions, Failure> {
    Ok(match fields {
        CPX_FIELDS_PERSONS => &mut languages.persons,
        CPX_FIELDS_INSTITUTIONS => &mut languages.institutions,
        CPX_FIELDS_TITLES => &mut languages.titles,
        CPX_FIELDS_JOURNALS => &mut languages.journals,
        CPX_FIELDS_PUBLISHERS => &mut languages.publishers,
        CPX_FIELDS_PLACES => &mut languages.places,
        _ => return Err(Failure::argument(format!("there are no fields {fields}"))),
    })
}

fn no_version(version: i32) -> Failure {
    Failure::argument(format!("there is no version {version} for this"))
}

/// Returns settings that only show the original. Free them with
/// `cpx_languages_free`.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_languages_new() -> *mut cpx_languages {
    Box::into_raw(Box::new(cpx_languages {
        languages: Multilingual::default(),
    }))
}

/// Adds the tag of a language, such as `ja-alalc97` or `en`, for one of the
/// versions `CPX_VERSION_...` except the original. The preferred one comes
/// first.
///
/// # Safety
///
/// `languages` must be settings that were not freed, `tag` must point to
/// `length` bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_languages_add(
    languages: *mut cpx_languages,
    version: i32,
    tag: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let languages = &mut handle_mut(languages)?.languages;
            let list = match version {
                CPX_VERSION_TRANSLITERATION => &mut languages.transliterations,
                CPX_VERSION_TRANSLATION => &mut languages.translations,
                CPX_VERSION_SORTING => &mut languages.sorting,
                _ => return Err(no_version(version)),
            };
            list.push(text(tag, length)?.to_owned());
            Ok(())
        })
    }
}

/// Sets the main version for some fields, which are `CPX_FIELDS_...`. The
/// original takes its place if the data does not have it.
///
/// # Safety
///
/// `languages` must be settings that were not freed, and `error` null or valid
/// for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_languages_set_main(
    languages: *mut cpx_languages,
    fields: i32,
    version: i32,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let versions = versions(&mut handle_mut(languages)?.languages, fields)?;
            versions.main = match version {
                CPX_VERSION_ORIGINAL => Version::Original,
                CPX_VERSION_TRANSLITERATION => Version::Transliteration,
                CPX_VERSION_TRANSLATION => Version::Translation,
                _ => return Err(no_version(version)),
            };
            Ok(())
        })
    }
}

/// Shows another version behind the main one, with a text in front of it and
/// one behind it, such as `" ["` and `"]"`.
///
/// # Safety
///
/// `languages` must be settings that were not freed, the texts must point to as
/// many bytes as their lengths say, and `error` must be null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_languages_show(
    languages: *mut cpx_languages,
    fields: i32,
    version: i32,
    prefix: *const c_char,
    prefix_length: usize,
    suffix: *const c_char,
    suffix_length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let versions = versions(&mut handle_mut(languages)?.languages, fields)?;
            let place = match version {
                CPX_VERSION_ORIGINAL => &mut versions.original,
                CPX_VERSION_TRANSLITERATION => &mut versions.transliteration,
                CPX_VERSION_TRANSLATION => &mut versions.translation,
                _ => return Err(no_version(version)),
            };
            let around = [text(prefix, prefix_length)?, text(suffix, suffix_length)?];
            *place = Some(around.map(str::to_owned));
            Ok(())
        })
    }
}

/// Frees settings. Documents with these settings do not need them any more. Null
/// is ignored.
///
/// # Safety
///
/// `languages` must be null or settings that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_languages_free(languages: *mut cpx_languages) {
    // SAFETY: the caller guarantees it.
    unsafe { free(languages) };
}
