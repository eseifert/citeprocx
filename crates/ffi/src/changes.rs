use citeprocx::{Changes, Document};

use crate::boundary::free;
use crate::texts::cpx_texts;

/// What an update has changed. The positions come with the new texts, in the
/// same order.
pub struct cpx_changes {
    citations: Vec<usize>,
    citation_texts: cpx_texts,
    entries: Vec<usize>,
    entry_texts: cpx_texts,
    order: bool,
}

impl cpx_changes {
    pub(crate) fn new(document: &Document, changes: Changes) -> Self {
        let citations = changes.citations.iter();
        let citation_texts = citations.map(|i| document.citation(*i).unwrap_or_default());
        // They are in the order of the bibliography.
        let mut entries = changes.entries.iter().copied().peekable();
        let all = document.bibliography().enumerate();
        let changed = all.filter(|(index, _)| entries.next_if_eq(index).is_some());
        cpx_changes {
            citation_texts: citation_texts.collect(),
            entry_texts: changed.map(|(_, entry)| entry.text).collect(),
            citations: changes.citations,
            entries: changes.entries,
            order: changes.order,
        }
    }
}

/// Returns the positions of a list and their number.
///
/// # Safety
///
/// `count` must be null or valid for writing.
unsafe fn positions(list: Option<&Vec<usize>>, count: *mut usize) -> *const usize {
    if !count.is_null() {
        // SAFETY: it is not null, and the caller guarantees the rest.
        unsafe { count.write(list.map_or(0, Vec::len)) };
    }
    list.map_or(std::ptr::null(), |list| list.as_ptr())
}

/// Returns the indices of all citations with a new text. They belong to the
/// changes.
///
/// # Safety
///
/// `changes` must be null or changes that were not freed, and `count` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_citations(
    changes: *const cpx_changes,
    count: *mut usize,
) -> *const usize {
    // SAFETY: the caller guarantees it.
    unsafe { positions(changes.as_ref().map(|changes| &changes.citations), count) }
}

/// Returns the new texts of these citations. The list belongs to the changes, so
/// do not free it.
///
/// # Safety
///
/// `changes` must be null or changes that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_citation_texts(
    changes: *const cpx_changes,
) -> *const cpx_texts {
    // SAFETY: the caller guarantees it.
    unsafe { changes.as_ref() }.map_or(std::ptr::null(), |changes| {
        &raw const changes.citation_texts
    })
}

/// Returns the positions of all bibliography entries with a new text. They
/// belong to the changes.
///
/// # Safety
///
/// As for `cpx_changes_citations`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_entries(
    changes: *const cpx_changes,
    count: *mut usize,
) -> *const usize {
    // SAFETY: the caller guarantees it.
    unsafe { positions(changes.as_ref().map(|changes| &changes.entries), count) }
}

/// Returns the new texts of these entries. The list belongs to the changes, so
/// do not free it.
///
/// # Safety
///
/// `changes` must be null or changes that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_entry_texts(changes: *const cpx_changes) -> *const cpx_texts {
    // SAFETY: the caller guarantees it.
    unsafe { changes.as_ref() }.map_or(std::ptr::null(), |changes| &raw const changes.entry_texts)
}

/// Whether entries of the bibliography were added, removed or moved. Then
/// `cpx_document_bibliography` has the new order.
///
/// # Safety
///
/// `changes` must be null or changes that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_order(changes: *const cpx_changes) -> bool {
    // SAFETY: the caller guarantees it.
    unsafe { changes.as_ref() }.is_some_and(|changes| changes.order)
}

/// Frees changes. Null is ignored.
///
/// # Safety
///
/// `changes` must be null or changes that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_changes_free(changes: *mut cpx_changes) {
    // SAFETY: the caller guarantees it.
    unsafe { free(changes) };
}
