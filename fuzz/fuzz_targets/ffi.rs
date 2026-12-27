//! Calls the C functions in any order and with any arguments that the rules in
//! the header allow. The address sanitizer finds memory errors, and leaks at the
//! end of the program.
#![no_main]
#![allow(clippy::missing_safety_doc)]

use std::ffi::c_char;
use std::ptr::{null, null_mut};

use citeprocx_ffi::*;
use libfuzzer_sys::fuzz_target;

const STYLES: [&[u8]; 4] = [
    include_bytes!("../seeds/ffi/notes.csl"),
    include_bytes!("../seeds/ffi/author-date.csl"),
    include_bytes!("../seeds/ffi/legal.csl"),
    include_bytes!("../seeds/ffi/dependent.csl"),
];
const LOCALE: &[u8] = include_bytes!("../seeds/ffi/locale.xml");
const VARIABLES: [&str; 8] = [
    "title", "author", "editor", "issued", "page", "volume", "language", "id",
];

struct Input<'i>(&'i [u8]);

impl<'i> Input<'i> {
    fn byte(&mut self) -> u8 {
        let (first, rest) = self.0.split_first().unwrap_or((&0, &[]));
        self.0 = rest;
        *first
    }

    /// A text of up to 255 bytes, which need not be UTF-8.
    fn text(&mut self) -> (*const c_char, usize) {
        let length = usize::from(self.byte()).min(self.0.len());
        let (text, rest) = self.0.split_at(length);
        self.0 = rest;
        match length {
            0 => (null(), 0),
            _ => (text.as_ptr().cast(), length),
        }
    }

    /// One of a few identifiers, so that calls often mean the same reference.
    fn id(&mut self) -> (*const c_char, usize) {
        match self.byte() {
            index @ 0..8 => (c"abcdefgh".as_ptr().wrapping_add(index.into()), 1),
            _ => self.text(),
        }
    }

    fn variable(&mut self) -> (*const c_char, usize) {
        match VARIABLES.get(usize::from(self.byte())) {
            Some(name) => (name.as_ptr().cast(), name.len()),
            None => self.text(),
        }
    }

    fn number(&mut self) -> i32 {
        i32::from(self.byte()) - 2
    }
}

/// Reads every byte of a text.
unsafe fn read(data: *const c_char, length: usize) {
    if data.is_null() {
        assert_eq!(length, 0);
        return;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length) };
    str::from_utf8(bytes).expect("the text is UTF-8");
}

unsafe fn read_texts(texts: *const cpx_texts) {
    let mut length = 0;
    unsafe {
        read(cpx_texts_data(texts, &raw mut length), length);
        let count = cpx_texts_count(texts);
        for index in 0..=count {
            let mut one = 0;
            read(cpx_texts_get(texts, index, &raw mut one), one);
        }
        if !texts.is_null() {
            assert_eq!(cpx_texts_offsets(texts).add(count).read(), length);
        }
    }
}

/// Reads and frees a list.
unsafe fn take(texts: *mut cpx_texts) {
    unsafe {
        read_texts(texts);
        cpx_texts_free(texts);
    }
}

/// Makes a call and reads its error.
unsafe fn call(body: impl FnOnce(*mut *mut cpx_error) -> cpx_status) -> bool {
    let mut error = null_mut();
    let status = body(&raw mut error);
    assert_ne!(status, CPX_ERROR_INTERNAL);
    assert_eq!(status == CPX_OK, error.is_null());
    unsafe {
        assert_eq!(cpx_error_status(error), status);
        let mut length = 0;
        read(cpx_error_message(error, &raw mut length), length);
        cpx_error_offset(error, &raw mut length);
        cpx_error_free(error);
    }
    status == CPX_OK
}

/// Puts a new handle in the place of an old one.
macro_rules! renew {
    ($place:expr, $free:ident, |$new:ident, $error:ident| $call:expr) => {{
        let mut handle = null_mut();
        let $new = &raw mut handle;
        let is_ok = call(|$error| $call);
        assert_eq!(is_ok, !handle.is_null());
        $free(std::mem::replace(&mut $place, handle));
    }};
}

unsafe fn step(input: &mut Input, state: &mut State) {
    let State {
        limits,
        style,
        locale,
        reference,
        references,
        citation,
        languages,
        document,
    } = state;
    let mut texts = null_mut();
    unsafe {
        match input.byte() % 42 {
            0 => {
                let xml = STYLES.get(usize::from(input.byte()));
                let (data, length) = match xml {
                    Some(xml) => (xml.as_ptr().cast(), xml.len()),
                    None => input.text(),
                };
                renew!(*style, cpx_style_free, |new, e| cpx_style_parse(
                    data, length, *limits, new, e
                ));
            }
            1 => {
                let copy = cpx_style_copy(*style);
                cpx_style_free(std::mem::replace(style, copy));
            }
            2 => {
                let mut l = 0;
                read(cpx_style_id(*style, &raw mut l), l);
                read(cpx_style_title(*style, &raw mut l), l);
                read(cpx_style_parent(*style, &raw mut l), l);
                read(cpx_style_default_locale(*style, &raw mut l), l);
                cpx_style_uses_notes(*style);
                cpx_style_has_bibliography(*style);
                cpx_style_hanging_indent(*style);
                cpx_style_entry_spacing(*style);
                cpx_style_line_spacing(*style);
                cpx_style_second_field_align(*style);
                call(|e| cpx_style_warnings(*style, &raw mut texts, e));
                take(texts);
            }
            3 => {
                let (lang, length) = input.text();
                call(|e| cpx_style_locales(*style, lang, length, &raw mut texts, e));
                take(texts);
            }
            4 => {
                let (lang, length) = input.text();
                call(|e| cpx_style_modules(*style, lang, length, *references, &raw mut texts, e));
                take(texts);
            }
            5 => {
                let ((name, length), module) = (input.text(), STYLES[2]);
                let (xml, size) = (module.as_ptr().cast(), module.len());
                call(|e| cpx_style_add_module(*style, name, length, xml, size, *limits, e));
            }
            6 => {
                let (data, length) = match input.byte() {
                    0 => input.text(),
                    _ => (LOCALE.as_ptr().cast(), LOCALE.len()),
                };
                renew!(*locale, cpx_locale_free, |new, e| cpx_locale_parse(
                    data, length, *limits, new, e
                ));
                let mut length = 0;
                read(cpx_locale_lang(*locale, &raw mut length), length);
            }
            7 => {
                let ((id, il), (kind, kl)) = (input.id(), input.text());
                renew!(*reference, cpx_reference_free, |new, e| cpx_reference_new(
                    id, il, kind, kl, new, e
                ));
            }
            8 => {
                let ((name, nl), (value, vl)) = (input.variable(), input.text());
                call(|e| cpx_reference_set(*reference, name, nl, value, vl, e));
            }
            9 | 10 => {
                let set = match input.byte() % 2 {
                    0 => cpx_reference_set_date,
                    _ => cpx_reference_set_date_end,
                };
                let ((name, length), year) = (input.variable(), input.number() * 100);
                let (month, day) = (input.number(), input.number());
                call(|e| set(*reference, name, length, year, month, day, e));
            }
            11 => {
                let ((name, nl), (family, fl), (given, gl)) =
                    (input.variable(), input.text(), input.text());
                call(|e| cpx_reference_add_name(*reference, name, nl, family, fl, given, gl, e));
            }
            12 => {
                let ((name, nl), (value, vl)) = (input.variable(), input.text());
                call(|e| cpx_reference_add_literal_name(*reference, name, nl, value, vl, e));
            }
            13 => {
                let (part, (value, length)) = (input.number(), input.text());
                call(|e| cpx_reference_set_name_part(*reference, part, value, length, e));
            }
            14 => {
                cpx_references_free(*references);
                *references = cpx_references_new(*limits);
            }
            15 | 16 => _ = call(|e| cpx_references_add(*references, *reference, e)),
            17 => {
                let (json, length) = input.text();
                renew!(*references, cpx_references_free, |new, e| {
                    cpx_references_parse(json, length, *limits, new, e)
                });
                call(|e| cpx_references_ids(*references, &raw mut texts, e));
                take(texts);
            }
            18 => {
                cpx_citation_free(*citation);
                *citation = cpx_citation_new(input.byte().into());
            }
            19 | 20 => {
                let (id, length) = input.id();
                call(|e| cpx_citation_add(*citation, id, length, e));
            }
            21 => {
                let (part, (value, length)) = (input.number(), input.text());
                call(|e| cpx_citation_set(*citation, part, value, length, e));
                call(|e| cpx_citation_set_authors(*citation, part, e));
            }
            22 => {
                let (which, value) = (input.number(), usize::from(input.byte()) * 16);
                if input.byte() == 0 {
                    // The defaults again.
                    cpx_limits_free(*limits);
                    *limits = cpx_limits_new();
                }
                call(|e| cpx_limits_set(*limits, which, value, e));
                cpx_limits_get(*limits, which);
            }
            23 => {
                let (version, (tag, length)) = (input.number(), input.text());
                call(|e| cpx_languages_add(*languages, version, tag, length, e));
                let (fields, version) = (input.number(), input.number());
                call(|e| cpx_languages_set_main(*languages, fields, version, e));
                let ((a, al), (b, bl)) = (input.text(), input.text());
                call(|e| cpx_languages_show(*languages, fields, version, a, al, b, bl, e));
                call(|e| cpx_document_set_languages(*document, *languages, e));
            }
            24 => {
                let ((lang, length), format) = (input.text(), input.number());
                let locales = [locale.cast_const()];
                let count = usize::from(!locale.is_null());
                let locales = locales.as_ptr();
                renew!(*document, cpx_document_free, |new, e| cpx_document_new(
                    *style, lang, length, locales, count, format, *limits, new, e
                ));
            }
            25 => {
                let ((lang, length), locales) = (input.text(), [locale.cast_const()]);
                let count = usize::from(!locale.is_null());
                let locales = locales.as_ptr();
                call(|e| {
                    cpx_document_set_style(*document, *style, lang, length, locales, count, e)
                });
            }
            26 | 27 => _ = call(|e| cpx_document_add_references(*document, *references, e)),
            28 => {
                let (json, length) = input.text();
                call(|e| cpx_document_add_json(*document, json, length, e));
                call(|e| cpx_document_set_abbreviations(*document, json, length, e));
            }
            29 => {
                let (id, length) = input.id();
                call(|e| cpx_document_remove_reference(*document, id, length, e));
            }
            30 => {
                let ((a, al), (b, bl)) = (input.id(), input.id());
                let (ids, lengths) = ([a, b], [al, bl]);
                let (ids, lengths) = (ids.as_ptr(), lengths.as_ptr());
                call(|e| cpx_document_set_uncited(*document, ids, lengths, 2, e));
            }
            31 | 32 => _ = call(|e| cpx_document_push_citation(*document, *citation, e)),
            33 => {
                let edit = match input.byte() % 2 {
                    0 => cpx_document_insert_citation,
                    _ => cpx_document_replace_citation,
                };
                let index = input.byte().into();
                call(|e| edit(*document, index, *citation, e));
            }
            34 => {
                let (from, to) = (input.byte().into(), input.byte());
                call(|e| cpx_document_move_citation(*document, from, to.into(), e));
                call(|e| cpx_document_set_note(*document, from, to.into(), e));
            }
            35 => {
                let index = input.byte().into();
                call(|e| cpx_document_remove_citation(*document, index, e));
            }
            36 => {
                call(|e| cpx_document_render_citation(*document, *citation, &raw mut texts, e));
                take(texts);
            }
            37 => _ = call(|e| cpx_document_set_links(*document, input.byte() % 2 == 1, e)),
            38 => {
                let [mut citations, mut entries, mut labels, mut errors] = [null_mut(); 4];
                let all = (&raw mut citations, &raw mut entries, &raw mut labels);
                let failed = match input.byte() % 2 {
                    0 => &raw mut errors,
                    _ => null_mut(),
                };
                let is_ok = match input.byte() % 2 {
                    0 => call(|e| {
                        cpx_document_render_each(
                            *document, *references, all.0, all.1, all.2, failed, e,
                        )
                    }),
                    _ => {
                        let (json, length) = input.text();
                        call(|e| {
                            cpx_document_render_each_json(
                                *document, json, length, all.0, all.1, all.2, failed, e,
                            )
                        })
                    }
                };
                assert_eq!(is_ok, !citations.is_null());
                assert_eq!(cpx_texts_count(citations), cpx_texts_count(entries));
                assert_eq!(cpx_texts_count(citations), cpx_texts_count(labels));
                if is_ok && !failed.is_null() {
                    assert_eq!(cpx_texts_count(citations), cpx_texts_count(errors));
                }
                for list in [citations, entries, labels, errors] {
                    take(list);
                }
            }
            _ => update(*document),
        }
    }
}

/// Updates a document and compares what has changed with all texts.
unsafe fn update(document: *mut cpx_document) {
    let (mut changes, mut count, mut length) = (null_mut(), 0, 0);
    unsafe {
        let is_ok = call(|e| cpx_document_update(document, &raw mut changes, e));
        assert_eq!(is_ok, !changes.is_null());
        cpx_changes_order(changes);
        for (get, list) in [
            (
                cpx_changes_citations as unsafe extern "C" fn(_, _) -> _,
                true,
            ),
            (cpx_changes_entries, false),
        ] {
            let positions: *const usize = get(changes.cast_const(), &raw mut count);
            let texts = match list {
                true => cpx_changes_citation_texts(changes),
                false => cpx_changes_entry_texts(changes),
            };
            read_texts(texts);
            assert_eq!(cpx_texts_count(texts), count);
            for index in 0..count {
                let position = positions.add(index).read();
                if list {
                    let new = cpx_texts_get(texts, index, &raw mut length);
                    let new = std::slice::from_raw_parts(new.cast::<u8>(), length);
                    let all = cpx_document_citation(document, position, &raw mut length);
                    assert!(!all.is_null());
                    let all = std::slice::from_raw_parts(all.cast::<u8>(), length);
                    assert_eq!(new, all);
                }
            }
        }
        cpx_changes_free(changes);

        let (mut ids, mut texts, mut labels) = (null_mut(), null_mut(), null_mut());
        call(|e| cpx_document_bibliography(document, &raw mut ids, &raw mut texts, e));
        assert_eq!(cpx_texts_count(ids), cpx_texts_count(texts));
        call(|e| cpx_document_labels(document, &raw mut labels, e));
        assert_eq!(cpx_texts_count(ids), cpx_texts_count(labels));
        take(labels);
        take(ids);
        take(texts);
        let mut texts = null_mut();
        call(|e| cpx_document_citations(document, &raw mut texts, e));
        assert_eq!(
            cpx_texts_count(texts),
            cpx_document_citation_count(document)
        );
        let mut runs = null_mut();
        let data = cpx_texts_data(texts, &raw mut length);
        call(|e| cpx_runs_parse(data, length, &raw mut runs, e));
        read_texts(cpx_runs_texts(runs));
        read_texts(cpx_runs_links(runs));
        let looks = cpx_runs_looks(runs);
        for index in 0..cpx_texts_count(cpx_runs_texts(runs)) {
            assert!(looks.add(index).read() < 1 << 13);
        }
        cpx_runs_free(runs);
        take(texts);
    }
}

struct State {
    limits: *mut cpx_limits,
    style: *mut cpx_style,
    locale: *mut cpx_locale,
    reference: *mut cpx_reference,
    references: *mut cpx_references,
    citation: *mut cpx_citation,
    languages: *mut cpx_languages,
    document: *mut cpx_document,
}

fuzz_target!(|data: &[u8]| {
    let mut input = Input(data);
    let mut state = State {
        limits: null_mut(),
        style: null_mut(),
        locale: null_mut(),
        reference: null_mut(),
        references: null_mut(),
        citation: null_mut(),
        languages: cpx_languages_new(),
        document: null_mut(),
    };
    while !input.0.is_empty() {
        unsafe { step(&mut input, &mut state) };
    }
    unsafe {
        update(state.document);
        cpx_limits_free(state.limits);
        cpx_style_free(state.style);
        cpx_locale_free(state.locale);
        cpx_reference_free(state.reference);
        cpx_references_free(state.references);
        cpx_citation_free(state.citation);
        cpx_languages_free(state.languages);
        cpx_document_free(state.document);
    }
});
