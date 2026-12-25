use std::ffi::c_char;

use citeprocx::{Authors, Citation, Cite};

use crate::boundary::{free, guard, handle_mut, text};
use crate::error::{Failure, cpx_error, cpx_status};

/// One or more references that are cited at the same place.
pub struct cpx_citation {
    pub(crate) citation: Citation,
}

/// Part of a cite: the place in the source, for example a page. It may start
/// with an abbreviated label, as in "vol. 3".
pub const CPX_CITE_LOCATOR: i32 = 0;
/// Part of a cite: the kind of locator, for example `chapter`. Pages if it is
/// not set.
pub const CPX_CITE_LABEL: i32 = 1;
/// Part of a cite: the text in front of it. It may contain the same markup as a
/// title.
pub const CPX_CITE_PREFIX: i32 = 2;
/// Part of a cite: the text behind it, also with markup.
pub const CPX_CITE_SUFFIX: i32 = 3;

/// The names of the authors, or what stands in for them, are shown as the style
/// wants it.
pub const CPX_AUTHORS_SHOWN: i32 = 0;
/// The authors are left out, as in "(1999)", because they stand in the text.
pub const CPX_AUTHORS_HIDDEN: i32 = 1;
/// Nothing but the authors is shown, in front of the other cites and without
/// the affixes of the style. For "Doe (1999)", add the same reference twice:
/// first with this value, then with `CPX_AUTHORS_HIDDEN`.
pub const CPX_AUTHORS_ONLY: i32 = 2;

/// Starts a citation without any cites. `note` is the number of its footnote or
/// endnote, or zero in the text. Free it with `cpx_citation_free`.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_citation_new(note: u32) -> *mut cpx_citation {
    let citation = Citation {
        note,
        ..Citation::default()
    };
    Box::into_raw(Box::new(cpx_citation { citation }))
}

/// Adds a cite of the reference with this `id`.
///
/// # Safety
///
/// `citation` must be a citation that was not freed, `id` must point to `length`
/// bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_citation_add(
    citation: *mut cpx_citation,
    id: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let cite = Cite::new(text(id, length)?);
            handle_mut(citation)?.citation.cites.push(cite);
            Ok(())
        })
    }
}

/// Sets a part, which is a `CPX_CITE_...`, of the cite that was added last.
///
/// # Safety
///
/// `citation` must be a citation that was not freed, `value` must point to
/// `length` bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_citation_set(
    citation: *mut cpx_citation,
    part: i32,
    value: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let cite = last_cite(handle_mut(citation)?)?;
            let place = match part {
                CPX_CITE_LOCATOR => &mut cite.locator,
                CPX_CITE_LABEL => &mut cite.label,
                CPX_CITE_PREFIX => &mut cite.prefix,
                CPX_CITE_SUFFIX => &mut cite.suffix,
                _ => return Err(Failure::argument(format!("a cite has no part {part}"))),
            };
            *place = text(value, length)?.to_owned();
            Ok(())
        })
    }
}

/// Sets what the cite that was added last shows of its authors, which is a
/// `CPX_AUTHORS_...`.
///
/// # Safety
///
/// `citation` must be a citation that was not freed, and `error` must be null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_citation_set_authors(
    citation: *mut cpx_citation,
    authors: i32,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            last_cite(handle_mut(citation)?)?.authors = match authors {
                CPX_AUTHORS_SHOWN => Authors::Shown,
                CPX_AUTHORS_HIDDEN => Authors::Hidden,
                CPX_AUTHORS_ONLY => Authors::Only,
                _ => {
                    let message = format!("{authors} says nothing about the authors");
                    return Err(Failure::argument(message));
                }
            };
            Ok(())
        })
    }
}

fn last_cite(citation: &mut cpx_citation) -> Result<&mut Cite, Failure> {
    let cite = citation.citation.cites.last_mut();
    cite.ok_or_else(|| Failure::argument("the citation has no cite"))
}

/// Frees a citation. Documents to which it was added do not need it any more.
/// Null is ignored.
///
/// # Safety
///
/// `citation` must be null or a citation that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_citation_free(citation: *mut cpx_citation) {
    // SAFETY: the caller guarantees it.
    unsafe { free(citation) };
}
