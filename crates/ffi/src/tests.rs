//! These tests call the functions as a C program would. They also run under
//! Miri, which finds memory errors, so they are small.

use std::ffi::c_char;
use std::ptr::{null, null_mut};

use super::*;

const STYLE: &str = r#"<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0" default-locale="de">
<info><id>http://example.org/a</id><title>A</title></info>
<citation><layout delimiter="; "><names variable="author"/><text variable="title" prefix=" " font-style="italic"/><text variable="locator" prefix=" "/></layout></citation>
<bibliography><sort><key variable="title"/></sort><layout><names variable="author"/><text variable="title" prefix=" "/><date variable="issued" form="numeric" prefix=" "/></layout></bibliography>
</style>"#;

const DEPENDENT: &str = r#"<style xmlns="http://purl.org/net/xbiblio/csl" version="1.0"><info><id>b</id><title>B</title><link rel="independent-parent" href="http://example.org/a"/></info></style>"#;

const LOCALE: &str = r#"<locale xmlns="http://purl.org/net/xbiblio/csl" version="1.0" xml:lang="de-DE"><date form="numeric"><date-part name="day" suffix="."/><date-part name="month" form="numeric" suffix="."/><date-part name="year"/></date><terms><term name="open-quote">„</term><term name="close-quote">“</term></terms></locale>"#;

const DATA: &str = r#"[{"id":"x","type":"book","title":"Zwei","author":[{"family":"Doe"}]},{"id":"y","type":"book","title":"Eins"}]"#;

fn c(text: &str) -> (*const c_char, usize) {
    (text.as_ptr().cast(), text.len())
}

/// Copies a text that belongs to a handle.
fn read(get: impl FnOnce(*mut usize) -> *const c_char) -> Option<String> {
    let mut length = usize::MAX;
    let data = get(&raw mut length);
    if data.is_null() {
        assert_eq!(length, 0);
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length) };
    Some(str::from_utf8(bytes).unwrap().to_owned())
}

fn list(texts: *const cpx_texts) -> Vec<String> {
    let count = unsafe { cpx_texts_count(texts) };
    let get = |i| read(|length| unsafe { cpx_texts_get(texts, i, length) }).unwrap();
    assert_eq!(read(|l| unsafe { cpx_texts_get(texts, count, l) }), None);
    (0..count).map(get).collect()
}

fn owned(texts: *mut cpx_texts) -> Vec<String> {
    let all = list(texts);
    unsafe { cpx_texts_free(texts) };
    all
}

/// Calls a function that must succeed.
#[track_caller]
fn ok(call: impl FnOnce(*mut *mut cpx_error) -> cpx_status) {
    let mut error = null_mut();
    let status = call(&raw mut error);
    let message = read(|length| unsafe { cpx_error_message(error, length) });
    assert_eq!((status, message), (CPX_OK, None));
}

/// Calls a function that must fail, and returns the message.
#[track_caller]
fn fails(status: cpx_status, call: impl FnOnce(*mut *mut cpx_error) -> cpx_status) -> String {
    let mut error = null_mut();
    assert_eq!(call(&raw mut error), status);
    assert_eq!(unsafe { cpx_error_status(error) }, status);
    let message = read(|length| unsafe { cpx_error_message(error, length) });
    unsafe { cpx_error_free(error) };
    message.unwrap()
}

fn style(xml: &str) -> *mut cpx_style {
    let (mut style, (data, length)) = (null_mut(), c(xml));
    ok(|e| unsafe { cpx_style_parse(data, length, null(), &raw mut style, e) });
    style
}

fn locale() -> *mut cpx_locale {
    let (mut locale, (data, length)) = (null_mut(), c(LOCALE));
    ok(|e| unsafe { cpx_locale_parse(data, length, null(), &raw mut locale, e) });
    locale
}

/// Frees the style and the locale before it returns.
fn document(format: i32) -> *mut cpx_document {
    let (style, locale) = (style(STYLE), locale());
    let (mut document, locales) = (null_mut(), [locale.cast_const()]);
    ok(|e| unsafe {
        let locales = locales.as_ptr();
        cpx_document_new(
            style,
            null(),
            0,
            locales,
            1,
            format,
            null(),
            &raw mut document,
            e,
        )
    });
    unsafe { cpx_style_free(style) };
    unsafe { cpx_locale_free(locale) };
    document
}

fn cite(id: &str, note: u32) -> *mut cpx_citation {
    let (citation, (id, length)) = (cpx_citation_new(note), c(id));
    ok(|e| unsafe { cpx_citation_add(citation, id, length, e) });
    citation
}

fn push(document: *mut cpx_document, id: &str, note: u32) {
    let citation = cite(id, note);
    ok(|e| unsafe { cpx_document_push_citation(document, citation, e) });
    unsafe { cpx_citation_free(citation) };
}

fn add_data(document: *mut cpx_document, json: &str) {
    let (data, length) = c(json);
    ok(|e| unsafe { cpx_document_add_json(document, data, length, e) });
}

fn update(document: *mut cpx_document) {
    ok(|e| unsafe { cpx_document_update(document, null_mut(), e) });
}

fn citations(document: *const cpx_document) -> Vec<String> {
    let mut texts = null_mut();
    ok(|e| unsafe { cpx_document_citations(document, &raw mut texts, e) });
    owned(texts)
}

fn entries(document: *const cpx_document) -> [Vec<String>; 2] {
    let (mut ids, mut texts) = (null_mut(), null_mut());
    ok(|e| unsafe { cpx_document_bibliography(document, &raw mut ids, &raw mut texts, e) });
    [owned(ids), owned(texts)]
}

#[test]
fn versions() {
    assert_eq!(cpx_abi_version(), CPX_ABI_VERSION);
    let version = cpx_version();
    let parts = [version >> 16, version >> 8 & 0xff, version & 0xff];
    assert_eq!(
        parts.map(|p| p.to_string()).join("."),
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn threads() {
    fn shared<T: Send + Sync>() {}
    fn movable<T: Send>() {}
    shared::<cpx_style>();
    shared::<cpx_locale>();
    shared::<cpx_references>();
    shared::<cpx_reference>();
    shared::<cpx_citation>();
    shared::<cpx_languages>();
    shared::<cpx_limits>();
    shared::<cpx_changes>();
    shared::<cpx_texts>();
    shared::<cpx_runs>();
    shared::<cpx_error>();
    movable::<cpx_document>();
}

#[test]
fn reads_locales() {
    let good = locale();
    let lang = read(|length| unsafe { cpx_locale_lang(good, length) });
    assert_eq!(lang.as_deref(), Some("de-DE"));
    unsafe { cpx_locale_free(good) };

    let (mut locale, (data, length)) = (null_mut(), c("<locale"));
    let mut error = null_mut();
    let status = unsafe { cpx_locale_parse(data, length, null(), &raw mut locale, &raw mut error) };
    assert_eq!(status, CPX_ERROR_SYNTAX);
    assert!(locale.is_null());
    let mut offset = usize::MAX;
    assert!(unsafe { cpx_error_offset(error, &raw mut offset) });
    assert!(offset <= length);
    unsafe { cpx_error_free(error) };
}

#[test]
fn describes_styles() {
    let (a, b) = (style(STYLE), style(DEPENDENT));
    let ask = |f: unsafe extern "C" fn(*const cpx_style, *mut usize) -> *const c_char| {
        [a, b].map(|style| read(|length| unsafe { f(style, length) }))
    };
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(ask(cpx_style_id), [some("http://example.org/a"), some("b")]);
    assert_eq!(ask(cpx_style_title), [some("A"), some("B")]);
    assert_eq!(ask(cpx_style_parent), [None, some("http://example.org/a")]);
    assert_eq!(ask(cpx_style_default_locale), [some("de"), None]);
    assert!(unsafe { cpx_style_uses_notes(a) && cpx_style_has_bibliography(a) });
    assert!(!unsafe { cpx_style_uses_notes(b) || cpx_style_has_bibliography(null()) });

    let layout = |style| unsafe {
        (
            cpx_style_hanging_indent(style),
            cpx_style_entry_spacing(style),
            cpx_style_line_spacing(style),
            cpx_style_second_field_align(style),
        )
    };
    let xml = STYLE.replace(
        "<bibliography>",
        "<bibliography hanging-indent='true' entry-spacing='0' line-spacing='2' second-field-align='margin'>",
    );
    let c = style(&xml);
    assert_eq!(layout(c), (true, 0, 2, CPX_SECOND_FIELD_ALIGN_MARGIN));
    unsafe { cpx_style_free(c) };
    for style in [a, b, null_mut()] {
        assert_eq!(layout(style), (false, 1, 1, CPX_SECOND_FIELD_ALIGN_NONE));
    }

    let mut texts = null_mut();
    ok(|e| unsafe { cpx_style_locales(a, null(), 0, &raw mut texts, e) });
    assert_eq!(owned(texts).first().map(String::as_str), Some("de-DE"));
    for style in [a, b] {
        ok(|e| unsafe { cpx_style_warnings(style, &raw mut texts, e) });
        assert!(owned(texts).is_empty());
    }
    let message = fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_style_locales(b, null(), 0, &raw mut texts, e)
    });
    assert!(message.contains("http://example.org/a"), "{message}");
    assert!(texts.is_null());
    unsafe { cpx_style_free(a) };
    unsafe { cpx_style_free(b) };
}

#[test]
fn explains_errors() {
    let parse = |xml: &[u8], limits: *const cpx_limits| {
        let (mut style, mut error, mut offset) = (null_mut(), null_mut(), usize::MAX);
        let data = xml.as_ptr().cast();
        let (style, error) = (&raw mut style, &raw mut error);
        let status = unsafe { cpx_style_parse(data, xml.len(), limits, style, error) };
        assert!(unsafe { *style }.is_null());
        assert_eq!(unsafe { cpx_error_status(*error) }, status);
        let has_offset = unsafe { cpx_error_offset(*error, &raw mut offset) };
        unsafe { cpx_error_free(*error) };
        (status, has_offset.then_some(offset))
    };
    assert_eq!(parse(b"<style", null()).0, CPX_ERROR_SYNTAX);
    assert_eq!(parse(b"<other/>", null()).0, CPX_ERROR_INVALID);
    let limits = cpx_limits_new();
    ok(|e| unsafe { cpx_limits_set(limits, CPX_LIMIT_XML_BYTES, 10, e) });
    assert_eq!(unsafe { cpx_limits_get(limits, CPX_LIMIT_XML_BYTES) }, 10);
    assert!(unsafe { cpx_limits_get(null(), CPX_LIMIT_XML_BYTES) } > 10);
    assert_eq!(unsafe { cpx_limits_get(limits, -1) }, 0);
    fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_limits_set(limits, 99, 1, e)
    });
    assert_eq!(parse(STYLE.as_bytes(), limits).0, CPX_ERROR_LIMIT);
    unsafe { cpx_limits_free(limits) };

    // The caller need not take the error.
    let mut style = null_mut();
    let status = unsafe { cpx_style_parse(null(), 1, null(), &raw mut style, null_mut()) };
    assert_eq!(status, CPX_ERROR_ARGUMENT);
}

#[test]
fn reports_misuse() {
    let (data, length) = c(LOCALE);
    let error = CPX_ERROR_ARGUMENT;
    fails(error, |e| unsafe {
        cpx_locale_parse(data, length, null(), null_mut(), e)
    });
    let document = document(CPX_FORMAT_HTML);
    let bytes = b"a\xff";
    let (id, length) = (bytes.as_ptr().cast(), bytes.len());
    fails(error, |e| unsafe {
        cpx_document_remove_reference(document, id, length, e)
    });
    fails(error, |e| unsafe {
        cpx_document_remove_reference(document, id, usize::MAX, e)
    });
    fails(error, |e| unsafe {
        cpx_document_push_citation(document, null(), e)
    });
    fails(error, |e| unsafe {
        cpx_document_set_uncited(document, null(), null(), 1, e)
    });
    fails(error, |e| unsafe {
        cpx_document_update(null_mut(), null_mut(), e)
    });
    let citation = cpx_citation_new(0);
    fails(error, |e| unsafe {
        cpx_citation_set(citation, 0, id, 1, e)
    });
    fails(error, |e| unsafe {
        cpx_citation_set_authors(citation, CPX_AUTHORS_ONLY, e)
    });
    unsafe { cpx_citation_free(citation) };
    unsafe { cpx_document_free(document) };

    let style = style(STYLE);
    let mut document = null_mut();
    fails(error, |e| unsafe {
        cpx_document_new(
            style,
            null(),
            0,
            null(),
            0,
            99,
            null(),
            &raw mut document,
            e,
        )
    });
    assert!(document.is_null());
    unsafe { cpx_style_free(style) };
}

#[test]
fn accepts_null_handles() {
    unsafe {
        cpx_error_free(null_mut());
        cpx_limits_free(null_mut());
        cpx_style_free(null_mut());
        cpx_locale_free(null_mut());
        cpx_references_free(null_mut());
        cpx_reference_free(null_mut());
        cpx_citation_free(null_mut());
        cpx_languages_free(null_mut());
        cpx_document_free(null_mut());
        cpx_changes_free(null_mut());
        cpx_texts_free(null_mut());
        cpx_runs_free(null_mut());
        assert!(cpx_style_copy(null()).is_null());
        assert!(cpx_texts_offsets(null()).is_null());
        assert!(cpx_changes_citation_texts(null()).is_null());
        assert!(cpx_changes_entry_texts(null()).is_null());
        assert!(cpx_runs_texts(null()).is_null() && cpx_runs_looks(null()).is_null());
        assert!(cpx_runs_links(null()).is_null());
        assert_eq!(cpx_document_citation_count(null()), 0);
    }
}

#[test]
fn renders_a_document() {
    let document = document(CPX_FORMAT_HTML);
    add_data(document, DATA);
    push(document, "x", 1);
    let y = c("y");
    let (ids, lengths) = ([y.0], [y.1]);
    ok(|e| unsafe { cpx_document_set_uncited(document, ids.as_ptr(), lengths.as_ptr(), 1, e) });
    assert_eq!(
        read(|l| unsafe { cpx_document_citation(document, 0, l) }),
        None
    );

    let mut changes = null_mut();
    ok(|e| unsafe { cpx_document_update(document, &raw mut changes, e) });
    let positions = |get: unsafe extern "C" fn(*const cpx_changes, *mut usize) -> *const usize| {
        let mut count = 0;
        let data = unsafe { get(changes, &raw mut count) };
        unsafe { std::slice::from_raw_parts(data, count) }.to_vec()
    };
    assert_eq!(positions(cpx_changes_citations), [0]);
    assert_eq!(positions(cpx_changes_entries), [0, 1]);
    assert_eq!(
        list(unsafe { cpx_changes_citation_texts(changes) }),
        ["Doe <i>Zwei</i>"]
    );
    assert_eq!(
        list(unsafe { cpx_changes_entry_texts(changes) }),
        [" Eins", "Doe Zwei"]
    );
    assert!(unsafe { cpx_changes_order(changes) });
    unsafe { cpx_changes_free(changes) };

    assert_eq!(entries(document), [["y", "x"], [" Eins", "Doe Zwei"]]);
    let first = read(|l| unsafe { cpx_document_citation(document, 0, l) });
    assert_eq!(first.as_deref(), Some("Doe <i>Zwei</i>"));
    unsafe { cpx_document_free(document) };
}

#[test]
fn edits_citations() {
    let document = document(CPX_FORMAT_PLAIN);
    add_data(document, DATA);
    push(document, "x", 1);
    let y = cite("y", 2);
    let set = |part, value| {
        let (value, length) = c(value);
        ok(|e| unsafe { cpx_citation_set(y, part, value, length, e) });
    };
    set(CPX_CITE_LOCATOR, "3");
    set(CPX_CITE_LABEL, "chapter");
    set(CPX_CITE_PREFIX, "see");
    set(CPX_CITE_SUFFIX, "etc.");
    ok(|e| unsafe { cpx_document_insert_citation(document, 0, y, e) });
    ok(|e| unsafe { cpx_document_push_citation(document, y, e) });
    ok(|e| unsafe { cpx_document_move_citation(document, 1, 0, e) });
    ok(|e| unsafe { cpx_document_remove_citation(document, 1, e) });
    ok(|e| unsafe { cpx_document_set_note(document, 0, 1, e) });
    assert_eq!(unsafe { cpx_document_citation_count(document) }, 2);
    update(document);
    assert_eq!(citations(document), ["Doe Zwei", "see Eins 3 etc."]);

    let x = cite("x", 0);
    for (authors, expected) in [
        (CPX_AUTHORS_ONLY, "Doe"),
        (CPX_AUTHORS_HIDDEN, " Zwei"),
        (CPX_AUTHORS_SHOWN, "Doe Zwei"),
    ] {
        ok(|e| unsafe { cpx_citation_set_authors(x, authors, e) });
        let mut text = null_mut();
        ok(|e| unsafe { cpx_document_render_citation(document, x, &raw mut text, e) });
        assert_eq!(owned(text), [expected]);
    }
    fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_citation_set_authors(x, 3, e)
    });
    unsafe { cpx_citation_free(x) };

    ok(|e| unsafe { cpx_document_replace_citation(document, 0, y, e) });
    update(document);
    assert_eq!(citations(document), ["see Eins 3 etc."; 2]);
    let invalid = CPX_ERROR_INVALID;
    fails(invalid, |e| unsafe {
        cpx_document_remove_citation(document, 2, e)
    });
    let (id, length) = c("y");
    fails(invalid, |e| unsafe {
        cpx_document_remove_reference(document, id, length, e)
    });

    let mut text = null_mut();
    ok(|e| unsafe { cpx_document_render_citation(document, y, &raw mut text, e) });
    assert_eq!(owned(text), ["see Eins 3 etc."]);
    unsafe { cpx_citation_free(y) };
    unsafe { cpx_document_free(document) };
}

#[test]
fn changes_the_style() {
    let document = document(CPX_FORMAT_PLAIN);
    add_data(document, DATA);
    push(document, "x", 1);
    update(document);
    let other = style(&STYLE.replace("prefix=\" \" font-style", "prefix=\": \" font-style"));
    ok(|e| unsafe { cpx_document_set_style(document, other, null(), 0, null(), 0, e) });
    unsafe { cpx_style_free(other) };
    // The texts are those of the last update until the next one.
    update(document);
    assert_eq!(citations(document), ["Doe: Zwei"]);
    unsafe { cpx_document_free(document) };
}

#[test]
fn builds_references() {
    let (mut reference, id, kind) = (null_mut(), c("x\"\n\\"), c("book"));
    ok(|e| unsafe { cpx_reference_new(id.0, id.1, kind.0, kind.1, &raw mut reference, e) });
    let (title, author, issued) = (c("title"), c("author"), c("issued"));
    let value = c("Ein \"Titel\"\u{1}");
    ok(|e| unsafe { cpx_reference_set(reference, title.0, title.1, value.0, value.1, e) });
    let (family, given) = (c("Kooning"), c("Willem"));
    let error = CPX_ERROR_ARGUMENT;
    fails(error, |e| unsafe {
        cpx_reference_set_name_part(reference, 0, given.0, given.1, e)
    });
    ok(|e| unsafe {
        let (family, given) = ((family.0, family.1), (given.0, given.1));
        cpx_reference_add_name(
            reference, author.0, author.1, family.0, family.1, given.0, given.1, e,
        )
    });
    let part = c("de");
    ok(|e| unsafe {
        let which = CPX_NAME_NON_DROPPING_PARTICLE;
        cpx_reference_set_name_part(reference, which, part.0, part.1, e)
    });
    fails(error, |e| unsafe {
        cpx_reference_set_name_part(reference, 9, part.0, part.1, e)
    });
    let name = c("ACME");
    ok(|e| unsafe {
        cpx_reference_add_literal_name(reference, author.0, author.1, name.0, name.1, e)
    });
    let (i, l) = issued;
    fails(error, |e| unsafe {
        cpx_reference_set_date_end(reference, i, l, 2021, 0, 0, e)
    });
    ok(|e| unsafe { cpx_reference_set_date(reference, i, l, 2020, 5, 17, e) });

    let references = unsafe { cpx_references_new(null()) };
    ok(|e| unsafe { cpx_references_add(references, reference, e) });
    unsafe { cpx_reference_free(reference) };
    let mut ids = null_mut();
    ok(|e| unsafe { cpx_references_ids(references, &raw mut ids, e) });
    assert_eq!(owned(ids), ["x\"\n\\"]);

    let document = document(CPX_FORMAT_PLAIN);
    ok(|e| unsafe { cpx_document_add_references(document, references, e) });
    unsafe { cpx_references_free(references) };
    push(document, "x\"\n\\", 0);
    update(document);
    let [_, texts] = entries(document);
    assert_eq!(texts.len(), 1);
    assert!(
        texts[0].starts_with("Willem de Kooning, ACME Ein „Titel“"),
        "{texts:?}"
    );
    assert!(texts[0].ends_with(" 17.5.2020"), "{texts:?}");
    unsafe { cpx_document_free(document) };
}

#[test]
fn limits_the_number_of_references() {
    let limits = cpx_limits_new();
    ok(|e| unsafe { cpx_limits_set(limits, CPX_LIMIT_REFERENCES, 1, e) });
    let references = unsafe { cpx_references_new(limits) };
    unsafe { cpx_limits_free(limits) };
    let (mut reference, id, kind) = (null_mut(), c("x"), c("book"));
    ok(|e| unsafe { cpx_reference_new(id.0, id.1, kind.0, kind.1, &raw mut reference, e) });
    ok(|e| unsafe { cpx_references_add(references, reference, e) });
    fails(CPX_ERROR_LIMIT, |e| unsafe {
        cpx_references_add(references, reference, e)
    });
    unsafe { cpx_reference_free(reference) };
    unsafe { cpx_references_free(references) };
}

#[test]
fn shows_other_languages() {
    let document = document(CPX_FORMAT_PLAIN);
    add_data(
        document,
        r#"[{"id":"x","type":"book","title":"Война","multi":{"_keys":{"title":{"en":"War"}}}}]"#,
    );
    push(document, "x", 0);
    let (languages, (tag, length)) = (cpx_languages_new(), c("en"));
    let (open, close) = (c(" ["), c("]"));
    let (titles, translation) = (CPX_FIELDS_TITLES, CPX_VERSION_TRANSLATION);
    ok(|e| unsafe { cpx_languages_add(languages, translation, tag, length, e) });
    ok(|e| unsafe {
        cpx_languages_show(
            languages,
            titles,
            translation,
            open.0,
            open.1,
            close.0,
            close.1,
            e,
        )
    });
    let error = CPX_ERROR_ARGUMENT;
    fails(error, |e| unsafe {
        cpx_languages_set_main(languages, 9, translation, e)
    });
    fails(error, |e| unsafe {
        cpx_languages_set_main(languages, titles, 3, e)
    });
    ok(|e| unsafe { cpx_document_set_languages(document, languages, e) });
    update(document);
    assert_eq!(citations(document), [" Война [War]"]);
    ok(|e| unsafe { cpx_languages_set_main(languages, titles, translation, e) });
    ok(|e| unsafe { cpx_document_set_languages(document, languages, e) });
    unsafe { cpx_languages_free(languages) };
    update(document);
    assert!(citations(document)[0].starts_with(" War"));
    unsafe { cpx_document_free(document) };
}

#[test]
fn takes_runs_apart() {
    let document = document(CPX_FORMAT_RUNS);
    add_data(document, DATA);
    push(document, "x", 0);
    update(document);
    let (mut runs, text) = (null_mut(), citations(document).remove(0));
    let (data, length) = c(&text);
    ok(|e| unsafe { cpx_runs_parse(data, length, &raw mut runs, e) });
    let texts = list(unsafe { cpx_runs_texts(runs) });
    let looks = unsafe { std::slice::from_raw_parts(cpx_runs_looks(runs), texts.len()) };
    assert_eq!(texts.concat(), "Doe Zwei");
    let last = texts.iter().zip(looks).next_back();
    assert_eq!(last, Some((&"Zwei".to_owned(), &CPX_LOOK_ITALIC)));
    unsafe { cpx_runs_free(runs) };
    unsafe { cpx_document_free(document) };
}

#[test]
fn links_identifiers() {
    let document = document(CPX_FORMAT_RUNS);
    add_data(
        document,
        r#"{"id":"x","type":"book","title":"A","DOI":"10.1/b"}"#,
    );
    let style = style(&STYLE.replace("variable=\"locator\"", "variable=\"DOI\""));
    ok(|e| unsafe { cpx_document_set_style(document, style, null(), 0, null(), 0, e) });
    unsafe { cpx_style_free(style) };
    push(document, "x", 0);
    for (links, target) in [(false, ""), (true, "https://doi.org/10.1/b")] {
        ok(|e| unsafe { cpx_document_set_links(document, links, e) });
        update(document);
        let (mut runs, text) = (null_mut(), citations(document).remove(0));
        let (data, length) = c(&text);
        ok(|e| unsafe { cpx_runs_parse(data, length, &raw mut runs, e) });
        let texts = list(unsafe { cpx_runs_texts(runs) });
        let links = list(unsafe { cpx_runs_links(runs) });
        assert_eq!(texts.len(), links.len());
        assert!(texts.concat().ends_with(" 10.1/b"));
        assert_eq!(links.last().map(String::as_str), Some(target));
        assert_eq!(links[0], "");
        unsafe { cpx_runs_free(runs) };
    }
    fails(CPX_ERROR_ARGUMENT, |e| unsafe {
        cpx_document_set_links(null_mut(), true, e)
    });
    unsafe { cpx_document_free(document) };
}

#[test]
fn renders_references_each_for_itself() {
    let document = document(CPX_FORMAT_HTML);
    let style = style(&STYLE.replace(
        "<layout><names",
        "<layout><text variable=\"citation-number\" display=\"left-margin\" suffix=\">\"/><names",
    ));
    ok(|e| unsafe { cpx_document_set_style(document, style, null(), 0, null(), 0, e) });
    unsafe { cpx_style_free(style) };
    let (mut references, (data, length)) = (null_mut(), c(DATA));
    ok(|e| unsafe { cpx_references_parse(data, length, null(), &raw mut references, e) });
    let [mut first, mut second, mut third] = [null_mut(); 3];
    ok(|e| unsafe {
        let (first, second, third) = (&raw mut first, &raw mut second, &raw mut third);
        cpx_document_render_each(document, references, first, second, third, null_mut(), e)
    });
    assert_eq!(owned(first), ["Doe <i>Zwei</i>", " <i>Eins</i>"]);
    assert!(owned(second)[1].ends_with("1&#62;</div> Eins"));
    assert_eq!(owned(third), ["1>", "1>"]);
    let mut from_json = null_mut();
    ok(|e| unsafe {
        let (labels, none) = (&raw mut from_json, null_mut());
        cpx_document_render_each_json(document, data, length, none, none, labels, none, e)
    });
    assert_eq!(owned(from_json), ["1>", "1>"]);
    // Nothing was added to the document, and lists can be left out.
    ok(|e| unsafe {
        let none = null_mut();
        cpx_document_render_each(document, references, none, none, none, none, e)
    });
    assert_eq!(entries(document)[0].len(), 0);

    ok(|e| unsafe { cpx_document_add_references(document, references, e) });
    unsafe { cpx_references_free(references) };
    push(document, "x", 0);
    push(document, "y", 0);
    update(document);
    let mut labels = null_mut();
    ok(|e| unsafe { cpx_document_labels(document, &raw mut labels, e) });
    assert_eq!(owned(labels), ["1>", "2>"]);
    unsafe { cpx_document_free(document) };
}

#[test]
fn gives_an_error_for_a_reference_that_exceeds_a_limit() {
    let (style, limits) = (style(STYLE), cpx_limits_new());
    ok(|e| unsafe { cpx_limits_set(limits, CPX_LIMIT_OUTPUT_BYTES, 20, e) });
    let mut document = null_mut();
    ok(|e| unsafe {
        let (none, format) = (null(), CPX_FORMAT_PLAIN);
        cpx_document_new(
            style,
            null(),
            0,
            none,
            0,
            format,
            limits,
            &raw mut document,
            e,
        )
    });
    unsafe { cpx_style_free(style) };
    unsafe { cpx_limits_free(limits) };
    let title = "x".repeat(30);
    let json = format!(r#"[{{"id": "a", "title": "A"}}, {{"id": "b", "title": "{title}"}}]"#);
    let (data, length) = c(&json);
    let [mut texts, mut errors] = [null_mut(); 2];
    ok(|e| unsafe {
        let (texts, errors, none) = (&raw mut texts, &raw mut errors, null_mut());
        cpx_document_render_each_json(document, data, length, none, texts, none, errors, e)
    });
    let (texts, errors) = (owned(texts), owned(errors));
    assert!(texts[0].ends_with('A') && errors[0].is_empty());
    assert!(texts[1].is_empty() && errors[1].starts_with("reference \"b\": "));
    // Without the list, nobody would notice that the texts are missing.
    let mut texts = null_mut();
    fails(CPX_ERROR_LIMIT, |e| unsafe {
        let (texts, none) = (&raw mut texts, null_mut());
        cpx_document_render_each_json(document, data, length, none, texts, none, none, e)
    });
    assert!(texts.is_null());
    unsafe { cpx_document_free(document) };
}

#[test]
fn shares_a_style_between_threads() {
    let style = style(STYLE);
    let address = style.expose_provenance();
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(move || {
                let style = std::ptr::with_exposed_provenance::<cpx_style>(address);
                let copy = unsafe { cpx_style_copy(style) };
                let mut document = null_mut();
                let format = CPX_FORMAT_PLAIN;
                ok(|e| unsafe {
                    cpx_document_new(
                        copy,
                        null(),
                        0,
                        null(),
                        0,
                        format,
                        null(),
                        &raw mut document,
                        e,
                    )
                });
                unsafe { cpx_style_free(copy) };
                add_data(document, DATA);
                push(document, "x", 0);
                update(document);
                assert_eq!(citations(document), ["Doe Zwei"]);
                unsafe { cpx_document_free(document) };
            });
        }
    });
    unsafe { cpx_style_free(style) };
}

#[test]
fn memory_for_arguments() {
    use crate::memory::{cpx_memory_free, cpx_memory_new};

    let memory = cpx_memory_new(10);
    assert!(!memory.is_null() && memory.addr().is_multiple_of(8));
    unsafe {
        memory.write_bytes(1, 10);
        cpx_memory_free(memory, 10);
        cpx_memory_free(null_mut(), 10);
    }
    assert!(cpx_memory_new(0).is_null());
    assert!(cpx_memory_new(usize::MAX).is_null());
}
