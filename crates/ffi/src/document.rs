use std::cell::Cell;
use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use citeprocx::{Abbreviations, Document, Error, Limits, OutputFormat, Reference, Rendered, Style};

use crate::boundary::{Out, array, bytes, free, give, guard, handle, handle_mut, optional, text};
use crate::changes::cpx_changes;
use crate::citation::cpx_citation;
use crate::error::{Failure, cpx_error, cpx_status};
use crate::languages::cpx_languages;
use crate::limits::{cpx_limits, limits_of};
use crate::locale::{cpx_locale, locales_of};
use crate::reference::cpx_references;
use crate::style::cpx_style;
use crate::texts::cpx_texts;

/// HTML. Text is escaped.
pub const CPX_FORMAT_HTML: i32 = 0;
/// Text without any markup. Escape it before you put it into HTML.
pub const CPX_FORMAT_PLAIN: i32 = 1;
/// LaTeX. The document has to define `\CSLLeftMargin`, `\CSLRightInline`,
/// `\CSLBlock` and `\CSLIndent`, each with one argument.
pub const CPX_FORMAT_LATEX: i32 = 2;
/// Typst markup.
pub const CPX_FORMAT_TYPST: i32 = 3;
/// A part of a document in the Rich Text Format.
pub const CPX_FORMAT_RTF: i32 = 4;
/// Markdown by the rules of CommonMark, with tags for what it cannot express.
pub const CPX_FORMAT_MARKDOWN: i32 = 5;
/// reStructuredText. Looks other than italic, bold, superscript and subscript
/// need a role that the document defines, such as `csl-small-caps`.
pub const CPX_FORMAT_RESTRUCTUREDTEXT: i32 = 6;
/// For programs that draw the text themselves. `cpx_runs_parse` takes it apart.
pub const CPX_FORMAT_RUNS: i32 = 7;

fn format_of(number: i32) -> Result<OutputFormat, Failure> {
    Ok(match number {
        CPX_FORMAT_HTML => OutputFormat::Html,
        CPX_FORMAT_PLAIN => OutputFormat::Plain,
        CPX_FORMAT_LATEX => OutputFormat::Latex,
        CPX_FORMAT_TYPST => OutputFormat::Typst,
        CPX_FORMAT_RTF => OutputFormat::Rtf,
        CPX_FORMAT_MARKDOWN => OutputFormat::Markdown,
        CPX_FORMAT_RESTRUCTUREDTEXT => OutputFormat::ReStructuredText,
        CPX_FORMAT_RUNS => OutputFormat::Runs,
        _ => return Err(Failure::argument(format!("there is no format {number}"))),
    })
}

/// The citations and the bibliography of a document. Only one thread at a time
/// can use it, but not always the same one.
///
/// Edits only take effect with `cpx_document_update`, which renders everything
/// that they change.
pub struct cpx_document {
    /// It borrows from `style`, so it comes first and is dropped first. Nothing
    /// may give out a reference with its lifetime.
    document: Document<'static>,
    style: Arc<Style>,
    /// They also apply to data that is added later.
    limits: Limits,
    /// There was a bug, so its state is unknown.
    is_broken: Cell<bool>,
}

/// Borrows a style for as long as a document has it.
///
/// # Safety
///
/// The result must not be used after the last `Arc` of the style is dropped.
unsafe fn extend(style: &Arc<Style>) -> &'static Style {
    // SAFETY: the pointer is valid while an `Arc` exists, which the caller
    // guarantees, and a style never changes.
    unsafe { &*Arc::as_ptr(style) }
}

impl cpx_document {
    fn check(&self) -> Result<(), Failure> {
        if self.is_broken.get() {
            Err(Failure::Internal)
        } else {
            Ok(())
        }
    }

    /// Runs something with the document. After a bug it is not used any more.
    fn watch<T>(&self, body: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
        self.check()?;
        catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(|_| {
            self.is_broken.set(true);
            Err(Failure::Internal)
        })
    }
}

/// Changes a document.
///
/// # Safety
///
/// `document` must be null or a document that nobody else uses meanwhile, and
/// `error` null or valid for writing.
unsafe fn change(
    document: *mut cpx_document,
    error: *mut *mut cpx_error,
    body: impl FnOnce(&mut Document<'static>, &Limits) -> Result<(), Failure>,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let whole = handle_mut(document)?;
            whole.check()?;
            let (inner, limits) = (&mut whole.document, &whole.limits);
            let result = catch_unwind(AssertUnwindSafe(|| body(inner, limits)));
            result.unwrap_or_else(|_| {
                whole.is_broken.set(true);
                Err(Failure::Internal)
            })
        })
    }
}

/// Starts a document.
///
/// `lang` is its language, such as `de-AT`. If it is null, that of the style is
/// used. `locales` are the files that `cpx_style_locales` lists, in any order.
/// `format` is a `CPX_FORMAT_...`. `limits` can be null for the defaults. The
/// document keeps what it needs of the style, the locales and the limits, so
/// they can be freed.
///
/// # Safety
///
/// `style` must be a style that was not freed, `lang` null or point to
/// `lang_length` bytes, `locales` point to `locale_count` locales that were not
/// freed, `limits` be null or limits that were not freed, `document` be valid
/// for writing, and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_new(
    style: *const cpx_style,
    lang: *const c_char,
    lang_length: usize,
    locales: *const *const cpx_locale,
    locale_count: usize,
    format: i32,
    limits: *const cpx_limits,
    document: *mut *mut cpx_document,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(document)?;
            let style = Arc::clone(handle(style)?.style()?);
            let lang = optional(lang, lang_length)?;
            let locales = locales_of(locales, locale_count)?;
            // The document stands next to the style and is dropped before it.
            let borrowed = extend(&style);
            let (format, limits) = (format_of(format)?, limits_of(limits));
            out.set(cpx_document {
                document: Document::new(borrowed, lang, &locales, format, limits.clone()),
                style,
                limits,
                is_broken: Cell::new(false),
            });
            Ok(())
        })
    }
}

/// Changes the style and the language, but keeps everything else. The next
/// update renders everything again.
///
/// # Safety
///
/// `document` must be a document that was not freed. For the others, see
/// `cpx_document_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_style(
    document: *mut cpx_document,
    style: *const cpx_style,
    lang: *const c_char,
    lang_length: usize,
    locales: *const *const cpx_locale,
    locale_count: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        let mut old = None;
        let status = guard(error, || {
            let whole = handle_mut(document)?;
            whole.check()?;
            let style = Arc::clone(handle(style)?.style()?);
            let lang = optional(lang, lang_length)?;
            let locales = locales_of(locales, locale_count)?;
            let borrowed = extend(&style);
            // Both are kept if there is a bug, because then nobody knows which
            // one the document has.
            let inner = &mut whole.document;
            let set = AssertUnwindSafe(|| inner.set_style(borrowed, lang, &locales));
            if catch_unwind(set).is_err() {
                whole.is_broken.set(true);
                std::mem::forget(style);
                return Err(Failure::Internal);
            }
            old = Some(std::mem::replace(&mut whole.style, style));
            Ok(())
        });
        // Only now does nothing borrow from it any more.
        drop(old);
        status
    }
}

/// Sets whether the variables `URL`, `DOI`, `PMID` and `PMCID` become links, in
/// the citations and in the bibliography. Every link starts with `http://` or
/// `https://`. Documents have none unless this is called, and
/// `CPX_FORMAT_PLAIN` never has any.
///
/// # Safety
///
/// `document` must be a document that was not freed, and `error` null or valid
/// for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_links(
    document: *mut cpx_document,
    links: bool,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            document.set_links(links);
            Ok(())
        })
    }
}

/// Adds the references of a list. One with a known `id` replaces the old one.
/// They only appear in the bibliography if they are cited or listed as uncited.
///
/// # Safety
///
/// `document` must be a document and `references` a list that were not freed,
/// and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_add_references(
    document: *mut cpx_document,
    references: *const cpx_references,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            document.add_references(handle(references)?.list.iter().cloned());
            Ok(())
        })
    }
}

/// The same for CSL-JSON, without a list. The limits of the document apply.
///
/// # Safety
///
/// `document` must be a document that was not freed, `json` must point to
/// `length` bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_add_json(
    document: *mut cpx_document,
    json: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, limits| {
            document.add_references(Reference::parse_all(bytes(json, length)?, limits)?);
            Ok(())
        })
    }
}

/// Sets short forms for titles, places, institutions and numbers. They replace
/// those from an earlier call. The JSON has a list for each jurisdiction and one
/// for all others:
///
/// `{"default": {"container-title": {"Journal of Biology": "J. Biol."}}}`
///
/// # Safety
///
/// As for `cpx_document_add_json`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_abbreviations(
    document: *mut cpx_document,
    json: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, limits| {
            document.set_abbreviations(Abbreviations::parse(bytes(json, length)?, limits)?);
            Ok(())
        })
    }
}

/// Sets which versions are shown of fields that the data has in several
/// languages.
///
/// # Safety
///
/// `document` must be a document and `languages` settings that were not freed,
/// and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_languages(
    document: *mut cpx_document,
    languages: *const cpx_languages,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            document.set_multilingual(handle(languages)?.languages.clone());
            Ok(())
        })
    }
}

/// Removes a reference that is no longer cited.
///
/// # Safety
///
/// `document` must be a document that was not freed, `id` must point to `length`
/// bytes, and `error` must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_remove_reference(
    document: *mut cpx_document,
    id: *const c_char,
    length: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            Ok(document.remove_reference(text(id, length)?)?)
        })
    }
}

/// Sets the references that stand in the bibliography without a citation. They
/// replace those from an earlier call.
///
/// # Safety
///
/// `document` must be a document that was not freed, `ids` must point to `count`
/// texts and `lengths` to their `count` lengths in bytes, and `error` must be
/// null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_uncited(
    document: *mut cpx_document,
    ids: *const *const c_char,
    lengths: *const usize,
    count: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            let ids = array(ids, count)?.iter().zip(array(lengths, count)?);
            let ids: Result<Vec<&str>, Failure> =
                ids.map(|(id, length)| text(*id, *length)).collect();
            Ok(document.set_uncited(ids?)?)
        })
    }
}

/// Returns how many citations the document has.
///
/// # Safety
///
/// `document` must be null or a document that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_citation_count(document: *const cpx_document) -> usize {
    // SAFETY: the caller guarantees it.
    unsafe { document.as_ref() }.map_or(0, |whole| whole.document.citation_count())
}

/// Adds a citation in front of the one with this index, or at the end if the
/// index is the number of citations.
///
/// # Safety
///
/// `document` must be a document and `citation` a citation that were not freed,
/// and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_insert_citation(
    document: *mut cpx_document,
    index: usize,
    citation: *const cpx_citation,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            let citation = handle(citation)?.citation.clone();
            Ok(document.insert_citation(index, citation)?)
        })
    }
}

/// Adds a citation at the end.
///
/// # Safety
///
/// As for `cpx_document_insert_citation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_push_citation(
    document: *mut cpx_document,
    citation: *const cpx_citation,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            Ok(document.push_citation(handle(citation)?.citation.clone())?)
        })
    }
}

/// Puts another citation at the place of the one with this index.
///
/// # Safety
///
/// As for `cpx_document_insert_citation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_replace_citation(
    document: *mut cpx_document,
    index: usize,
    citation: *const cpx_citation,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            let citation = handle(citation)?.citation.clone();
            Ok(document.replace_citation(index, citation)?)
        })
    }
}

/// Removes a citation.
///
/// # Safety
///
/// `document` must be a document that was not freed, and `error` null or valid
/// for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_remove_citation(
    document: *mut cpx_document,
    index: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            document.remove_citation(index)?;
            Ok(())
        })
    }
}

/// Moves a citation, so that it has the index `to` afterwards.
///
/// # Safety
///
/// As for `cpx_document_remove_citation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_move_citation(
    document: *mut cpx_document,
    from: usize,
    to: usize,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            Ok(document.move_citation(from, to)?)
        })
    }
}

/// Changes the number of the note in which a citation stands.
///
/// # Safety
///
/// As for `cpx_document_remove_citation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_set_note(
    document: *mut cpx_document,
    index: usize,
    note: u32,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            Ok(document.set_note(index, note)?)
        })
    }
}

/// Renders everything that has changed since the last update. `changes` says
/// what has a new text, and can be null.
///
/// If one citation or entry exceeds a limit, the error names it, and all texts
/// stay as they were. The document can be used again after the cause is
/// corrected.
///
/// # Safety
///
/// `document` must be a document that was not freed, and `changes` and `error`
/// null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_update(
    document: *mut cpx_document,
    changes: *mut *mut cpx_changes,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        let mut out = Out::new(changes).ok();
        change(document, error, |document, _| {
            let changes = document.update()?;
            if let Some(out) = out.take() {
                out.set(cpx_changes::new(document, changes));
            }
            Ok(())
        })
    }
}

/// Returns the text of a citation as of the last update, or null if it has none
/// yet. It belongs to the document and stays valid until the next change.
///
/// # Safety
///
/// `document` must be null or a document that was not freed, and `length` null
/// or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_citation(
    document: *const cpx_document,
    index: usize,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe {
        let whole = document.as_ref().filter(|whole| !whole.is_broken.get());
        give(
            whole.and_then(|whole| whole.document.citation(index)),
            length,
        )
    }
}

/// Lists the texts of all citations as of the last update.
///
/// # Safety
///
/// `document` must be a document that was not freed, `texts` valid for writing,
/// and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_citations(
    document: *const cpx_document,
    texts: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(texts)?;
            let whole = handle(document)?;
            out.set(whole.watch(|| {
                let document = &whole.document;
                let all = 0..document.citation_count();
                Ok(all
                    .map(|i| document.citation(i).unwrap_or_default())
                    .collect())
            })?);
            Ok(())
        })
    }
}

/// Lists the entries of the bibliography as of the last update. There are none
/// if the style has no bibliography. `ids` gets the `id` of the reference for
/// each entry. Either list can be null.
///
/// # Safety
///
/// `document` must be a document that was not freed, and `ids`, `texts` and
/// `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_bibliography(
    document: *const cpx_document,
    ids: *mut *mut cpx_texts,
    texts: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        let (ids, texts) = (Out::new(ids).ok(), Out::new(texts).ok());
        guard(error, || {
            let whole = handle(document)?;
            let (all_ids, all_texts) = whole.watch(|| {
                let list = |part: fn(citeprocx::Entry<'_>) -> &str| -> cpx_texts {
                    whole.document.bibliography().map(part).collect()
                };
                Ok((
                    ids.is_some().then(|| list(|entry| entry.id)),
                    texts.is_some().then(|| list(|entry| entry.text)),
                ))
            })?;
            for (out, list) in [(ids, all_ids), (texts, all_texts)] {
                if let (Some(out), Some(list)) = (out, list) {
                    out.set(list);
                }
            }
            Ok(())
        })
    }
}

/// Gives what stands in the left margin of each entry of the bibliography, for
/// example `[1] `, without any markup. A label is empty if the style has no such
/// part. The longest one tells how wide the column has to be. The texts of the
/// entries contain them as well.
///
/// # Safety
///
/// `document` must be a document that was not freed, `labels` valid for
/// writing, and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_labels(
    document: *const cpx_document,
    labels: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        guard(error, || {
            let out = Out::new(labels)?;
            let whole = handle(document)?;
            let all = whole.watch(|| {
                let entries = whole.document.bibliography();
                Ok(entries.map(|entry| entry.label).collect())
            })?;
            out.set(all);
            Ok(())
        })
    }
}

/// Renders each reference of a list as if it were the only one in a document
/// that cites it once, for example for the results of a search. Only the style
/// and the settings of the document count. It does not get the references, and
/// those that it has make no difference.
///
/// Each list has one text for each reference, in the same order: a citation,
/// the entry of the bibliography, the label as in `cpx_document_labels`, and
/// what is wrong. That is empty, except for a reference that exceeds a limit,
/// which has no other texts. Pass null for a list that you do not need. Without
/// `errors`, such a reference makes the whole call fail with `CPX_ERROR_LIMIT`.
///
/// # Safety
///
/// `document` must be a document and `references` a list that were not freed,
/// and `citations`, `entries`, `labels`, `errors` and `error` null or valid for
/// writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_render_each(
    document: *mut cpx_document,
    references: *const cpx_references,
    citations: *mut *mut cpx_texts,
    entries: *mut *mut cpx_texts,
    labels: *mut *mut cpx_texts,
    errors: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        let lists = [citations, entries, labels, errors].map(|list| Out::new(list).ok());
        change(document, error, |document, _| {
            let references = handle(references)?.list.iter().cloned();
            give_each(&document.render_each(references)?, lists)
        })
    }
}

/// The same for CSL-JSON, without a list. The limits of the document apply.
///
/// # Safety
///
/// `document` must be a document that was not freed, `json` must point to
/// `length` bytes, and `citations`, `entries`, `labels`, `errors` and `error`
/// must be null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_render_each_json(
    document: *mut cpx_document,
    json: *const c_char,
    length: usize,
    citations: *mut *mut cpx_texts,
    entries: *mut *mut cpx_texts,
    labels: *mut *mut cpx_texts,
    errors: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        let lists = [citations, entries, labels, errors].map(|list| Out::new(list).ok());
        change(document, error, |document, limits| {
            let references = Reference::parse_all(bytes(json, length)?, limits)?;
            give_each(&document.render_each(references)?, lists)
        })
    }
}

type Each = Result<Rendered, Error>;

/// Gives the texts to those who want them. If they do not want the errors, the
/// first one is returned, so that nobody takes its empty texts for a result.
fn give_each(all: &[Each], lists: [Option<Out<cpx_texts>>; 4]) -> Result<(), Failure> {
    if lists[3].is_none() {
        for each in all {
            each.as_ref().map_err(Clone::clone)?;
        }
    }
    let parts: [fn(&Each) -> &str; 4] = [
        |each| each.as_ref().map_or("", |rendered| &rendered.citation),
        |each| each.as_ref().map_or("", |rendered| &rendered.text),
        |each| each.as_ref().map_or("", |rendered| &rendered.label),
        |each| each.as_ref().err().map_or("", |error| error.message()),
    ];
    for (list, part) in lists.into_iter().zip(parts) {
        if let Some(list) = list {
            list.set(all.iter().map(part).collect());
        }
    }
    Ok(())
}

/// Renders a citation without adding it to the document, for example for a
/// preview. The references must belong to the bibliography since the last
/// update. The list has one text.
///
/// # Safety
///
/// `document` must be a document and `citation` a citation that were not freed,
/// `text` valid for writing, and `error` null or valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_render_citation(
    document: *mut cpx_document,
    citation: *const cpx_citation,
    text: *mut *mut cpx_texts,
    error: *mut *mut cpx_error,
) -> cpx_status {
    // SAFETY: the caller guarantees it for all arguments.
    unsafe {
        change(document, error, |document, _| {
            let out = Out::new(text)?;
            let rendered = document.render_citation(&handle(citation)?.citation)?;
            out.set([rendered.as_str()].into_iter().collect());
            Ok(())
        })
    }
}

/// Frees a document. Null is ignored.
///
/// # Safety
///
/// `document` must be null or a document that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_document_free(document: *mut cpx_document) {
    // SAFETY: the caller guarantees it.
    unsafe { free(document) };
}
