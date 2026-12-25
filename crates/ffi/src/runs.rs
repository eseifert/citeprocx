use std::ffi::c_char;

use citeprocx::{Block, Run, Script, Slant, Weight};

use crate::boundary::{Out, free, guard, text};
use crate::error::{cpx_error, cpx_status};
use crate::texts::cpx_texts;

/// Pieces of a text that look the same everywhere.
pub struct cpx_runs {
    texts: cpx_texts,
    looks: Vec<u32>,
    links: cpx_texts,
}

/// Italic letters.
pub const CPX_LOOK_ITALIC: u32 = 1 << 0;
/// Slanted letters.
pub const CPX_LOOK_OBLIQUE: u32 = 1 << 1;
/// Bold letters.
pub const CPX_LOOK_BOLD: u32 = 1 << 2;
/// Thin letters.
pub const CPX_LOOK_LIGHT: u32 = 1 << 3;
/// Small letters look like small capitals.
pub const CPX_LOOK_SMALL_CAPS: u32 = 1 << 4;
/// There is a line below the text.
pub const CPX_LOOK_UNDERLINE: u32 = 1 << 5;
/// Superscript.
pub const CPX_LOOK_SUPERSCRIPT: u32 = 1 << 6;
/// Subscript.
pub const CPX_LOOK_SUBSCRIPT: u32 = 1 << 7;
/// The run is the first one in one of the parts below, or behind it.
pub const CPX_LOOK_STARTS_PART: u32 = 1 << 8;
/// The run belongs to a paragraph of its own.
pub const CPX_LOOK_PARAGRAPH: u32 = 1 << 9;
/// The run stands to the left of the entry, for example as its number.
pub const CPX_LOOK_LEFT_MARGIN: u32 = 1 << 10;
/// The run stands to the right of the left margin.
pub const CPX_LOOK_RIGHT_INLINE: u32 = 1 << 11;
/// The run belongs to an indented paragraph.
pub const CPX_LOOK_INDENT: u32 = 1 << 12;

fn look(run: &Run) -> u32 {
    let slant = match run.slant {
        Slant::Normal => 0,
        Slant::Italic => CPX_LOOK_ITALIC,
        Slant::Oblique => CPX_LOOK_OBLIQUE,
    };
    let weight = match run.weight {
        Weight::Normal => 0,
        Weight::Bold => CPX_LOOK_BOLD,
        Weight::Light => CPX_LOOK_LIGHT,
    };
    let script = match run.script {
        Script::Normal => 0,
        Script::Super => CPX_LOOK_SUPERSCRIPT,
        Script::Sub => CPX_LOOK_SUBSCRIPT,
    };
    let block = match run.block {
        None => 0,
        Some(Block::Paragraph) => CPX_LOOK_PARAGRAPH,
        Some(Block::LeftMargin) => CPX_LOOK_LEFT_MARGIN,
        Some(Block::RightInline) => CPX_LOOK_RIGHT_INLINE,
        Some(Block::Indent) => CPX_LOOK_INDENT,
    };
    let when = |is_set: bool, bit| if is_set { bit } else { 0 };
    slant
        | weight
        | script
        | block
        | when(run.small_caps, CPX_LOOK_SMALL_CAPS)
        | when(run.underline, CPX_LOOK_UNDERLINE)
        | when(run.starts_block, CPX_LOOK_STARTS_PART)
}

/// Takes a text of a document with `CPX_FORMAT_RUNS` apart.
///
/// # Safety
///
/// `data` must point to `length` bytes, `runs` must be valid for writing, and
/// `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_runs_parse(
    data: *const c_char,
    length: usize,
    runs: *mut *mut cpx_runs,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(runs)?;
            let data = text(data, length)?;
            out.set(cpx_runs {
                texts: citeprocx::runs(data).map(|run| run.text).collect(),
                looks: citeprocx::runs(data).map(|run| look(&run)).collect(),
                links: citeprocx::runs(data)
                    .map(|run| run.link.unwrap_or_default())
                    .collect(),
            });
            Ok(())
        })
    }
}

/// Returns the texts of the runs, without markup or escaping. The list belongs
/// to the runs, so do not free it.
///
/// # Safety
///
/// `runs` must be null or runs that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_runs_texts(runs: *const cpx_runs) -> *const cpx_texts {
    // SAFETY: the caller guarantees it.
    unsafe { runs.as_ref() }.map_or(std::ptr::null(), |runs| &raw const runs.texts)
}

/// Returns the look of each run, put together from `CPX_LOOK_...`. There are as
/// many as texts. They belong to the runs.
///
/// # Safety
///
/// `runs` must be null or runs that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_runs_looks(runs: *const cpx_runs) -> *const u32 {
    // SAFETY: the caller guarantees it.
    unsafe { runs.as_ref() }.map_or(std::ptr::null(), |runs| runs.looks.as_ptr())
}

/// Returns the target of the link to which each run belongs, or an empty text.
/// There are as many as texts. The list belongs to the runs, so do not free it.
///
/// # Safety
///
/// `runs` must be null or runs that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_runs_links(runs: *const cpx_runs) -> *const cpx_texts {
    // SAFETY: the caller guarantees it.
    unsafe { runs.as_ref() }.map_or(std::ptr::null(), |runs| &raw const runs.links)
}

/// Frees runs. Null is ignored.
///
/// # Safety
///
/// `runs` must be null or runs that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_runs_free(runs: *mut cpx_runs) {
    // SAFETY: the caller guarantees it.
    unsafe { free(runs) };
}
