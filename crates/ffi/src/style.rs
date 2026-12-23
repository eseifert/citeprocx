use std::ffi::c_char;
use std::sync::Arc;

use citeprocx::{DependentStyle, Style, StyleFile};

use crate::boundary::{Out, bytes, free, give, guard, handle, optional};
use crate::error::{Failure, cpx_error, cpx_status};
use crate::limits::{cpx_limits, limits_of};
use crate::texts::cpx_texts;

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
/// that this version does not know.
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
            let style = handle(style)?.style()?;
            let messages: Vec<String> = style.warnings().iter().map(|w| w.to_string()).collect();
            out.set(messages.iter().map(String::as_str).collect());
            Ok(())
        })
    }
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
