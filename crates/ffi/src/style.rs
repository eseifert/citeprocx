use std::ffi::c_char;
use std::sync::Arc;

use citeprocx::{DependentStyle, SecondFieldAlign, Style, StyleFile};

use crate::boundary::{
    Out, bytes, free, give, guard, guard_value, handle, handle_mut, optional, text,
};
use crate::error::{Failure, cpx_error, cpx_status};
use crate::limits::{cpx_limits, limits_of};
use crate::reference::cpx_references;
use crate::texts::cpx_texts;

/// The first field of a bibliography entry does not stand apart.
pub const CPX_SECOND_FIELD_ALIGN_NONE: i32 = 0;
/// The first field of an entry, such as its number, starts at the margin of the
/// text, and the rest is aligned next to it.
pub const CPX_SECOND_FIELD_ALIGN_FLUSH: i32 = 1;
/// The first field of an entry stands in the margin, and the rest starts at the
/// margin of the text.
pub const CPX_SECOND_FIELD_ALIGN_MARGIN: i32 = 2;

/// A compiled style. Any number of documents and threads can use one at the
/// same time.
pub struct cpx_style {
    pub(crate) content: Content,
}

#[derive(Clone)]
pub(crate) enum Content {
    /// Documents share it, so the handle can be freed before them.
    Independent(Arc<Style>),
    Dependent(Arc<DependentStyle>),
}

impl cpx_style {
    pub(crate) fn style(&self) -> Result<&Arc<Style>, Failure> {
        match &self.content {
            Content::Independent(style) => Ok(style),
            Content::Dependent(style) => Err(Failure::argument(format!(
                "the style only names its parent {:?}",
                style.parent()
            ))),
        }
    }
}

/// Reads and compiles a style file. `limits` can be null for the defaults.
///
/// Many styles for single journals only name another style. For them,
/// `cpx_style_parent` returns the address of the one to load instead.
///
/// # Safety
///
/// `xml` must point to `length` bytes, `limits` must be null or limits that were
/// not freed, `style` must be valid for writing, and `error` null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_parse(
    xml: *const c_char,
    length: usize,
    limits: *const cpx_limits,
    style: *mut *mut cpx_style,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(style)?;
            let content = match StyleFile::parse(bytes(xml, length)?, &limits_of(limits))? {
                StyleFile::Independent(style) => Content::Independent(Arc::from(style)),
                StyleFile::Dependent(style) => Content::Dependent(Arc::new(style)),
            };
            out.set(cpx_style { content });
            Ok(())
        })
    }
}

/// Returns the identifier, usually an address. It belongs to the style.
///
/// # Safety
///
/// `style` must be null or a style that was not freed, and `length` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_id(
    style: *const cpx_style,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe {
        let id = style.as_ref().map(|style| match &style.content {
            Content::Independent(style) => style.id(),
            Content::Dependent(style) => style.id(),
        });
        give(id, length)
    }
}

/// Returns the name for a list of styles. It belongs to the style.
///
/// # Safety
///
/// As for `cpx_style_id`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_title(
    style: *const cpx_style,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe {
        let title = style.as_ref().map(|style| match &style.content {
            Content::Independent(style) => style.title(),
            Content::Dependent(style) => style.title(),
        });
        give(title, length)
    }
}

/// Returns the identifier of the style to use instead, or null if the style can
/// be used itself. It belongs to the style.
///
/// # Safety
///
/// As for `cpx_style_id`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_parent(
    style: *const cpx_style,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe {
        let parent = style.as_ref().and_then(|style| match &style.content {
            Content::Independent(_) => None,
            Content::Dependent(style) => Some(style.parent()),
        });
        give(parent, length)
    }
}

/// Returns the language that the style is meant for, or null if it names none.
/// It belongs to the style. If a style only names another one, pass this
/// language to the document.
///
/// # Safety
///
/// As for `cpx_style_id`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_default_locale(
    style: *const cpx_style,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe {
        let lang = style.as_ref().and_then(|style| match &style.content {
            Content::Independent(style) => style.default_locale(),
            Content::Dependent(style) => style.default_locale(),
        });
        give(lang, length)
    }
}

/// Whether citations belong into footnotes or endnotes.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_uses_notes(style: *const cpx_style) -> bool {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    style.is_some_and(|style| style.uses_notes())
}

/// Whether the style has a bibliography at all.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_has_bibliography(style: *const cpx_style) -> bool {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    style.is_some_and(|style| style.has_bibliography())
}

/// Whether all lines of a bibliography entry but the first are indented. The
/// program that lays out the entries has to do this, and also what the next
/// three functions tell.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_hanging_indent(style: *const cpx_style) -> bool {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    style.is_some_and(|style| style.hanging_indent())
}

/// The space between two bibliography entries, as a multiple of the height of a
/// line. One if the style does not say it.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_entry_spacing(style: *const cpx_style) -> u32 {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    style.map_or(1, |style| style.entry_spacing().into())
}

/// The distance of the lines in the bibliography, as a multiple of the height of
/// a line. One if the style does not say it.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_line_spacing(style: *const cpx_style) -> u32 {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    style.map_or(1, |style| style.line_spacing().into())
}

/// Whether the first field of a bibliography entry stands apart, and how, as one
/// of the constants with `CPX_SECOND_FIELD_ALIGN`.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_second_field_align(style: *const cpx_style) -> i32 {
    // SAFETY: the caller guarantees it.
    let style = unsafe { style.as_ref() }.and_then(|style| style.style().ok());
    match style.and_then(|style| style.second_field_align()) {
        None => CPX_SECOND_FIELD_ALIGN_NONE,
        Some(SecondFieldAlign::Flush) => CPX_SECOND_FIELD_ALIGN_FLUSH,
        Some(SecondFieldAlign::Margin) => CPX_SECOND_FIELD_ALIGN_MARGIN,
    }
}

/// Lists the languages of the locale files that a document needs, the most
/// important one first. A file that is missing only makes its terms fall back to
/// the next one. The codes are safe to use in file names.
///
/// `lang` is the language of the document. If it is null, that of the style is
/// used.
///
/// # Safety
///
/// `style` must be a style that was not freed, `lang` null or point to
/// `lang_length` bytes, `locales` valid for writing, and `error` null or valid
/// for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_locales(
    style: *const cpx_style,
    lang: *const c_char,
    lang_length: usize,
    locales: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(locales)?;
            let files = handle(style)?
                .style()?
                .locales(optional(lang, lang_length)?);
            out.set(files.iter().map(String::as_str).collect());
            Ok(())
        })
    }
}

/// Lists problems that do not keep the style from working, such as variables
/// that this version does not know. A style that only names its parent has none.
///
/// # Safety
///
/// `style` must be a style that was not freed, `warnings` valid for writing, and
/// `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_warnings(
    style: *const cpx_style,
    warnings: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(warnings)?;
            let messages: Vec<String> = match &handle(style)?.content {
                Content::Independent(style) => {
                    style.warnings().iter().map(|w| w.to_string()).collect()
                }
                Content::Dependent(_) => Vec::new(),
            };
            out.set(messages.iter().map(String::as_str).collect());
            Ok(())
        })
    }
}

/// CSL-M: lists the names of the modules that could hold the rules for these
/// references and were not added yet, such as `us+ny`. The published ones are in
/// files such as `juris-us+ny.csl`. Load those that exist, pass them to
/// `cpx_style_add_module`, and ask again, because a module can refer to another
/// one. A missing module is no error. The names are safe to use in file names.
///
/// # Safety
///
/// `references` must be a list that was not freed, and `names` valid for
/// writing. For the others, see `cpx_style_locales`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_modules(
    style: *const cpx_style,
    lang: *const c_char,
    lang_length: usize,
    references: *const cpx_references,
    names: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(names)?;
            let (style, references) = (handle(style)?.style()?, handle(references)?);
            let names = style.modules(optional(lang, lang_length)?, &references.list);
            out.set(names.iter().map(String::as_str).collect());
            Ok(())
        })
    }
}

/// CSL-M: adds the module with one of the names from `cpx_style_modules`. If
/// this fails, the style works as before. Documents only use it after
/// `cpx_document_set_style`.
///
/// This changes the handle, so no other thread may use it meanwhile. Add modules
/// to a copy if the style is shared.
///
/// # Safety
///
/// `style` must be a style that was not freed, `name` and `xml` must point to as
/// many bytes as their lengths say, `limits` must be null or limits that were
/// not freed, and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_add_module(
    style: *mut cpx_style,
    name: *const c_char,
    name_length: usize,
    xml: *const c_char,
    xml_length: usize,
    limits: *const cpx_limits,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let whole = handle_mut(style)?;
            // A copy, because documents may still use this one, and because it
            // must stay as it is if there is a bug.
            let mut style = Style::clone(whole.style()?);
            let xml = bytes(xml, xml_length)?;
            style.add_module(text(name, name_length)?, xml, &limits_of(limits))?;
            whole.content = Content::Independent(Arc::new(style));
            Ok(())
        })
    }
}

/// Returns another handle for the same style, or null for null. This takes no
/// time, because both share the content until one of them changes.
///
/// # Safety
///
/// `style` must be null or a style that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_copy(style: *const cpx_style) -> *mut cpx_style {
    guard_value(std::ptr::null_mut(), || {
        // SAFETY: the caller guarantees it.
        unsafe { style.as_ref() }.map_or(std::ptr::null_mut(), |style| {
            let content = style.content.clone();
            Box::into_raw(Box::new(cpx_style { content }))
        })
    })
}

/// Frees a style. Documents that use it keep what they need. Null is ignored.
///
/// # Safety
///
/// `style` must be null or a style that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_style_free(style: *mut cpx_style) {
    // SAFETY: the caller guarantees it.
    unsafe { free(style) };
}
