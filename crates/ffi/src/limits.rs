use citeprocx::Limits;

use crate::boundary::{free, guard, guard_value, handle_mut};
use crate::error::{Failure, cpx_error, cpx_status};

/// Upper bounds for the input and the work it causes. They are counted in bytes
/// and items, not in time, so that the same input always gives the same result.
/// The defaults leave ample room above all published styles.
pub struct cpx_limits {
    pub(crate) limits: Limits,
}

/// Size of a style or locale file in bytes.
pub const CPX_LIMIT_XML_BYTES: i32 = 0;
/// Number of elements in a style or locale file.
pub const CPX_LIMIT_XML_ELEMENTS: i32 = 1;
/// Nesting of elements in a style or locale file.
pub const CPX_LIMIT_XML_DEPTH: i32 = 2;
/// Nesting of macro calls in a style.
pub const CPX_LIMIT_MACRO_DEPTH: i32 = 3;
/// Size of reference data in bytes.
pub const CPX_LIMIT_JSON_BYTES: i32 = 4;
/// Nesting of arrays and objects in reference data.
pub const CPX_LIMIT_JSON_DEPTH: i32 = 5;
/// Number of references in one input.
pub const CPX_LIMIT_REFERENCES: i32 = 6;
/// Work for one cite or bibliography entry.
pub const CPX_LIMIT_RENDER_STEPS: i32 = 7;
/// Work for all cites and entries of one update, on average.
pub const CPX_LIMIT_AVERAGE_RENDER_STEPS: i32 = 8;
/// Work to tell the ambiguous cites of a document apart.
pub const CPX_LIMIT_DISAMBIGUATION_STEPS: i32 = 9;
/// What each reference adds to the limit before.
pub const CPX_LIMIT_AVERAGE_DISAMBIGUATION_STEPS: i32 = 10;
/// Size of one citation or bibliography entry in bytes, without markup.
pub const CPX_LIMIT_OUTPUT_BYTES: i32 = 11;
/// Size of all texts that a document keeps, in bytes.
pub const CPX_LIMIT_DOCUMENT_BYTES: i32 = 12;

fn place(limits: &mut Limits, which: i32) -> Option<&mut usize> {
    Some(match which {
        CPX_LIMIT_XML_BYTES => &mut limits.xml_bytes,
        CPX_LIMIT_XML_ELEMENTS => &mut limits.xml_elements,
        CPX_LIMIT_XML_DEPTH => &mut limits.xml_depth,
        CPX_LIMIT_MACRO_DEPTH => &mut limits.macro_depth,
        CPX_LIMIT_JSON_BYTES => &mut limits.json_bytes,
        CPX_LIMIT_JSON_DEPTH => &mut limits.json_depth,
        CPX_LIMIT_REFERENCES => &mut limits.references,
        CPX_LIMIT_RENDER_STEPS => &mut limits.render_steps,
        CPX_LIMIT_AVERAGE_RENDER_STEPS => &mut limits.average_render_steps,
        CPX_LIMIT_DISAMBIGUATION_STEPS => &mut limits.disambiguation_steps,
        CPX_LIMIT_AVERAGE_DISAMBIGUATION_STEPS => &mut limits.average_disambiguation_steps,
        CPX_LIMIT_OUTPUT_BYTES => &mut limits.output_bytes,
        CPX_LIMIT_DOCUMENT_BYTES => &mut limits.document_bytes,
        _ => return None,
    })
}

/// The limits of a handle, or the default if it is null.
///
/// # Safety
///
/// It must be null or limits that are not freed or changed meanwhile.
pub(crate) unsafe fn limits_of(limits: *const cpx_limits) -> Limits {
    // SAFETY: the caller guarantees it.
    let limits = unsafe { limits.as_ref() };
    limits.map(|l| l.limits.clone()).unwrap_or_default()
}

/// Returns the default limits, to change some of them. Free them with
/// `cpx_limits_free`.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_limits_new() -> *mut cpx_limits {
    Box::into_raw(Box::new(cpx_limits {
        limits: Limits::default(),
    }))
}

/// Sets one of the limits, which is a `CPX_LIMIT_...`.
///
/// # Safety
///
/// `limits` must be limits that were not freed, and `error` null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_limits_set(
    limits: *mut cpx_limits,
    which: i32,
    value: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for both.
    unsafe {
        guard(error, || {
            let limits = &mut handle_mut(limits)?.limits;
            let unknown = || Failure::argument(format!("there is no limit {which}"));
            *place(limits, which).ok_or_else(unknown)? = value;
            Ok(())
        })
    }
}

/// Returns one of the limits, or zero if there is none with this number. Null
/// stands for the default limits.
///
/// # Safety
///
/// `limits` must be null or limits that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_limits_get(limits: *const cpx_limits, which: i32) -> usize {
    guard_value(0, || {
        // SAFETY: the caller guarantees it.
        let mut limits = unsafe { limits_of(limits) };
        place(&mut limits, which).map_or(0, |value| *value)
    })
}

/// Frees limits. Null is ignored.
///
/// # Safety
///
/// `limits` must be null or limits that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_limits_free(limits: *mut cpx_limits) {
    // SAFETY: the caller guarantees it.
    unsafe { free(limits) };
}
