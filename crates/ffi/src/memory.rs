//! Memory for the arguments of a WebAssembly module, whose caller can only
//! pass what lies in the memory of the module. Native programs have their own.

use std::alloc::{Layout, alloc, dealloc};

/// Enough for text, pointers and lengths.
const ALIGNMENT: usize = 8;

fn layout(size: usize) -> Option<Layout> {
    Layout::from_size_align(size, ALIGNMENT)
        .ok()
        .filter(|layout| layout.size() > 0)
}

/// Returns memory with this size in bytes, or null if it is zero or if there is
/// not enough left. What it contains is not defined.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_memory_new(size: usize) -> *mut u8 {
    layout(size).map_or(std::ptr::null_mut(), |layout| {
        // SAFETY: the size is not zero.
        unsafe { alloc(layout) }
    })
}

/// Frees memory. Null is ignored.
///
/// # Safety
///
/// `memory` must be null or come from `cpx_memory_new` with the same size, and
/// must not have been freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_memory_free(memory: *mut u8, size: usize) {
    if let Some(layout) = layout(size)
        && !memory.is_null()
    {
        // SAFETY: the caller guarantees that it was allocated with this layout.
        unsafe { dealloc(memory, layout) };
    }
}
