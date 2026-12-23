use std::ffi::c_char;

use crate::boundary::{free, give};

/// A list of texts. All of them stand behind each other in one piece of memory,
/// so a binding can copy the whole list at once.
#[derive(Default)]
pub struct cpx_texts {
    text: String,
    /// The start of each text and the end of the last one.
    offsets: Vec<usize>,
}

impl<'t> FromIterator<&'t str> for cpx_texts {
    fn from_iter<I: IntoIterator<Item = &'t str>>(texts: I) -> Self {
        let mut list = cpx_texts {
            text: String::new(),
            offsets: vec![0],
        };
        for text in texts {
            list.text.push_str(text);
            list.offsets.push(list.text.len());
        }
        list
    }
}

impl cpx_texts {
    fn count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    fn get(&self, index: usize) -> Option<&str> {
        let start = *self.offsets.get(index)?;
        let end = *self.offsets.get(index.checked_add(1)?)?;
        self.text.get(start..end)
    }
}

/// Returns the number of texts.
///
/// # Safety
///
/// `texts` must be null or a list that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_texts_count(texts: *const cpx_texts) -> usize {
    // SAFETY: the caller guarantees it.
    unsafe { texts.as_ref() }.map_or(0, cpx_texts::count)
}

/// Returns one of the texts, or null if the index is too large. It belongs to
/// the list.
///
/// # Safety
///
/// `texts` must be null or a list that was not freed, and `length` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_texts_get(
    texts: *const cpx_texts,
    index: usize,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe { give(texts.as_ref().and_then(|texts| texts.get(index)), length) }
}

/// Returns all texts in one piece, without anything between them. They belong
/// to the list.
///
/// # Safety
///
/// `texts` must be null or a list that was not freed, and `length` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_texts_data(
    texts: *const cpx_texts,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe { give(texts.as_ref().map(|texts| texts.text.as_str()), length) }
}

/// Returns where each text starts in the data. There is one number more than
/// there are texts, which is the end of the last one. They belong to the list.
///
/// # Safety
///
/// `texts` must be null or a list that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_texts_offsets(texts: *const cpx_texts) -> *const usize {
    // SAFETY: the caller guarantees it.
    unsafe { texts.as_ref() }.map_or(std::ptr::null(), |texts| texts.offsets.as_ptr())
}

/// Frees a list. Null is ignored.
///
/// # Safety
///
/// `texts` must be null or a list that was not freed before, and that does not
/// belong to another handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_texts_free(texts: *mut cpx_texts) {
    // SAFETY: the caller guarantees it.
    unsafe { free(texts) };
}
