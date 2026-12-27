/* citeprocx.h: a processor for the Citation Style Language (CSL).
 * Licensed under MIT or Apache-2.0.
 * Made by cbindgen from crates/ffi. Do not edit it.
 *
 * All functions follow these rules:
 *
 * - Handles such as cpx_style and cpx_document are opaque. Free each one that
 *   a function gives you with the function whose name ends in _free. They
 *   ignore null. No handle needs another one to stay alive.
 * - A function that can fail returns a cpx_status, which is CPX_OK or a
 *   CPX_ERROR_... It writes results through pointers, and null if it fails.
 *   The last argument can be null. If it is not, a failure stores an error
 *   there, which you free with cpx_error_free, and success stores null.
 * - Text is UTF-8. It is passed as a pointer and a length in bytes, needs no
 *   zero byte at its end, and has none if the library returns it. Print it
 *   with "%.*s". A pointer can be null if the length is zero. The length to
 *   which a function writes can be null.
 * - Text and arrays that a function returns directly belong to the handle and
 *   are valid until it is changed or freed.
 * - The library keeps no pointer that you pass. It copies what it needs.
 * - Several threads can use the same handle at once in functions that take it
 *   as const, except for cpx_document, which only one thread at a time can
 *   use. Functions that change or free a handle need it for themselves. All
 *   handles can move to other threads.
 * - Later versions can add constants, so expect a status that you do not know.
 * - The library does no file, network or environment access and never calls
 *   back. Styles, locales and data can be untrusted. */

#ifndef CITEPROCX_H
#define CITEPROCX_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// Changes with every incompatible change of the functions in this header.
#define CPX_ABI_VERSION 2

// Part of a cite: the place in the source, for example a page. It may start
// with an abbreviated label, as in "vol. 3".
#define CPX_CITE_LOCATOR 0

// Part of a cite: the kind of locator, for example `chapter`. Pages if it is
// not set.
#define CPX_CITE_LABEL 1

// Part of a cite: the text in front of it. It may contain the same markup as a
// title.
#define CPX_CITE_PREFIX 2

// Part of a cite: the text behind it, also with markup.
#define CPX_CITE_SUFFIX 3

// The names of the authors, or what stands in for them, are shown as the style
// wants it.
#define CPX_AUTHORS_SHOWN 0

// The authors are left out, as in "(1999)", because they stand in the text.
#define CPX_AUTHORS_HIDDEN 1

// Nothing but the authors is shown, in front of the other cites and without
// the affixes of the style. For "Doe (1999)", add the same reference twice:
// first with this value, then with `CPX_AUTHORS_HIDDEN`.
#define CPX_AUTHORS_ONLY 2

// HTML. Text is escaped.
#define CPX_FORMAT_HTML 0

// Text without any markup. Escape it before you put it into HTML.
#define CPX_FORMAT_PLAIN 1

// LaTeX. The document has to define `\CSLLeftMargin`, `\CSLRightInline`,
// `\CSLBlock` and `\CSLIndent`, each with one argument.
#define CPX_FORMAT_LATEX 2

// Typst markup.
#define CPX_FORMAT_TYPST 3

// A part of a document in the Rich Text Format.
#define CPX_FORMAT_RTF 4

// Markdown by the rules of CommonMark, with tags for what it cannot express.
#define CPX_FORMAT_MARKDOWN 5

// reStructuredText. Looks other than italic, bold, superscript and subscript
// need a role that the document defines, such as `csl-small-caps`.
#define CPX_FORMAT_RESTRUCTUREDTEXT 6

// For programs that draw the text themselves. `cpx_runs_parse` takes it apart.
#define CPX_FORMAT_RUNS 7

// The field itself.
#define CPX_VERSION_ORIGINAL 0

// The first transliteration that was added and that the field has.
#define CPX_VERSION_TRANSLITERATION 1

// The first translation that was added and that the field has.
#define CPX_VERSION_TRANSLATION 2

// Only for `cpx_languages_add`: the version by which references are sorted
// instead of the original.
#define CPX_VERSION_SORTING 3

// Names of persons.
#define CPX_FIELDS_PERSONS 0

// Names of institutions.
#define CPX_FIELDS_INSTITUTIONS 1

// Titles of works, series and events, and genres and media.
#define CPX_FIELDS_TITLES 2

// Titles of journals and other containers, and names of archives.
#define CPX_FIELDS_JOURNALS 3

// Names of publishers.
#define CPX_FIELDS_PUBLISHERS 4

// Places of publishers, events and archives, and jurisdictions.
#define CPX_FIELDS_PLACES 5

// Size of a style or locale file in bytes.
#define CPX_LIMIT_XML_BYTES 0

// Number of elements in a style or locale file.
#define CPX_LIMIT_XML_ELEMENTS 1

// Nesting of elements in a style or locale file.
#define CPX_LIMIT_XML_DEPTH 2

// Nesting of macro calls in a style.
#define CPX_LIMIT_MACRO_DEPTH 3

// Size of reference data in bytes.
#define CPX_LIMIT_JSON_BYTES 4

// Nesting of arrays and objects in reference data.
#define CPX_LIMIT_JSON_DEPTH 5

// Number of references in one input.
#define CPX_LIMIT_REFERENCES 6

// Work for one cite or bibliography entry.
#define CPX_LIMIT_RENDER_STEPS 7

// Work for all cites and entries of one update, on average.
#define CPX_LIMIT_AVERAGE_RENDER_STEPS 8

// Work to tell the ambiguous cites of a document apart.
#define CPX_LIMIT_DISAMBIGUATION_STEPS 9

// What each reference adds to the limit before.
#define CPX_LIMIT_AVERAGE_DISAMBIGUATION_STEPS 10

// Size of one citation or bibliography entry in bytes, without markup.
#define CPX_LIMIT_OUTPUT_BYTES 11

// Size of all texts that a document keeps, in bytes.
#define CPX_LIMIT_DOCUMENT_BYTES 12

// Part of a name: a particle that is left out if only the family name is
// shown, such as "von" in "Ludwig von Beethoven".
#define CPX_NAME_DROPPING_PARTICLE 0

// Part of a name: a particle that always stays, such as "de" in "Willem de
// Kooning".
#define CPX_NAME_NON_DROPPING_PARTICLE 1

// Part of a name: a suffix such as "Jr.".
#define CPX_NAME_SUFFIX 2

// Italic letters.
#define CPX_LOOK_ITALIC (1 << 0)

// Slanted letters.
#define CPX_LOOK_OBLIQUE (1 << 1)

// Bold letters.
#define CPX_LOOK_BOLD (1 << 2)

// Thin letters.
#define CPX_LOOK_LIGHT (1 << 3)

// Small letters look like small capitals.
#define CPX_LOOK_SMALL_CAPS (1 << 4)

// There is a line below the text.
#define CPX_LOOK_UNDERLINE (1 << 5)

// Superscript.
#define CPX_LOOK_SUPERSCRIPT (1 << 6)

// Subscript.
#define CPX_LOOK_SUBSCRIPT (1 << 7)

// The run is the first one in one of the parts below, or behind it.
#define CPX_LOOK_STARTS_PART (1 << 8)

// The run belongs to a paragraph of its own.
#define CPX_LOOK_PARAGRAPH (1 << 9)

// The run stands to the left of the entry, for example as its number.
#define CPX_LOOK_LEFT_MARGIN (1 << 10)

// The run stands to the right of the left margin.
#define CPX_LOOK_RIGHT_INLINE (1 << 11)

// The run belongs to an indented paragraph.
#define CPX_LOOK_INDENT (1 << 12)

// The first field of a bibliography entry does not stand apart.
#define CPX_SECOND_FIELD_ALIGN_NONE 0

// The first field of an entry, such as its number, starts at the margin of the
// text, and the rest is aligned next to it.
#define CPX_SECOND_FIELD_ALIGN_FLUSH 1

// The first field of an entry stands in the margin, and the rest starts at the
// margin of the text.
#define CPX_SECOND_FIELD_ALIGN_MARGIN 2

// What an update has changed. The positions come with the new texts, in the
// same order.
typedef struct cpx_changes cpx_changes;

// One or more references that are cited at the same place.
typedef struct cpx_citation cpx_citation;

// The citations and the bibliography of a document. Only one thread at a time
// can use it, but not always the same one.
//
// Edits only take effect with `cpx_document_update`, which renders everything
// that they change.
typedef struct cpx_document cpx_document;

// Explains why a function failed.
typedef struct cpx_error cpx_error;

// What a document shows of fields that the data has in several languages, as in
// the `multi` objects of Jurism. By default this is the original.
typedef struct cpx_languages cpx_languages;

// Upper bounds for the input and the work it causes. They are counted in bytes
// and items, not in time, so that the same input always gives the same result.
// The defaults leave ample room above all published styles.
typedef struct cpx_limits cpx_limits;

// The terms, dates and punctuation of a language. It never changes, so any
// number of threads can use one at the same time.
typedef struct cpx_locale cpx_locale;

// A reference that is put together field by field, for programs that have no
// CSL-JSON.
typedef struct cpx_reference cpx_reference;

// A list of references.
typedef struct cpx_references cpx_references;

// Pieces of a text that look the same everywhere.
typedef struct cpx_runs cpx_runs;

// A compiled style. Any number of documents and threads can use one at the
// same time.
typedef struct cpx_style cpx_style;

// A list of texts. All of them stand behind each other in one piece of memory,
// so a binding can copy the whole list at once.
typedef struct cpx_texts cpx_texts;

// The result of a function that can fail.
typedef int32_t cpx_status;

// Success.
#define CPX_OK 0

// The input is not well-formed XML or JSON.
#define CPX_ERROR_SYNTAX 1

// The input is well-formed, but not a valid style, locale or reference, or a
// call names a reference or citation that does not exist.
#define CPX_ERROR_INVALID 2

// The input or the work that it causes exceeds one of the `cpx_limits`.
#define CPX_ERROR_LIMIT 3

// An argument is null, not UTF-8 or a number without a meaning. This is a
// mistake in the calling program.
#define CPX_ERROR_ARGUMENT 4

// A bug in the library. A document in which it happens cannot be used any
// more, only freed.
#define CPX_ERROR_INTERNAL 5

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Returns the `CPX_ABI_VERSION` of the library. Programs that load it at run
// time should compare it with that of the header they were made for.
uint32_t cpx_abi_version(void);

// Returns the version of the library as `major << 16 | minor << 8 | patch`.
uint32_t cpx_version(void);

// Returns the indices of all citations with a new text. They belong to the
// changes.
//
// # Safety
//
// `changes` must be null or changes that were not freed, and `count` null or
// valid for writing.
const size_t *cpx_changes_citations(const cpx_changes *changes, size_t *count);

// Returns the new texts of these citations. The list belongs to the changes, so
// do not free it.
//
// # Safety
//
// `changes` must be null or changes that were not freed.
const cpx_texts *cpx_changes_citation_texts(const cpx_changes *changes);

// Returns the positions of all bibliography entries with a new text. They
// belong to the changes.
//
// # Safety
//
// As for `cpx_changes_citations`.
const size_t *cpx_changes_entries(const cpx_changes *changes, size_t *count);

// Returns the new texts of these entries. The list belongs to the changes, so
// do not free it.
//
// # Safety
//
// `changes` must be null or changes that were not freed.
const cpx_texts *cpx_changes_entry_texts(const cpx_changes *changes);

// Whether entries of the bibliography were added, removed or moved. Then
// `cpx_document_bibliography` has the new order.
//
// # Safety
//
// `changes` must be null or changes that were not freed.
bool cpx_changes_order(const cpx_changes *changes);

// Frees changes. Null is ignored.
//
// # Safety
//
// `changes` must be null or changes that were not freed before.
void cpx_changes_free(cpx_changes *changes);

// Starts a citation without any cites. `note` is the number of its footnote or
// endnote, or zero in the text. Free it with `cpx_citation_free`.
cpx_citation *cpx_citation_new(uint32_t note);

// Adds a cite of the reference with this `id`.
//
// # Safety
//
// `citation` must be a citation that was not freed, `id` must point to `length`
// bytes, and `error` must be null or valid for writing.
cpx_status cpx_citation_add(cpx_citation *citation,
                            const char *id,
                            size_t length,
                            cpx_error **error);

// Sets a part, which is a `CPX_CITE_...`, of the cite that was added last.
//
// # Safety
//
// `citation` must be a citation that was not freed, `value` must point to
// `length` bytes, and `error` must be null or valid for writing.
cpx_status cpx_citation_set(cpx_citation *citation,
                            int32_t part,
                            const char *value,
                            size_t length,
                            cpx_error **error);

// Sets what the cite that was added last shows of its authors, which is a
// `CPX_AUTHORS_...`.
//
// # Safety
//
// `citation` must be a citation that was not freed, and `error` must be null or
// valid for writing.
cpx_status cpx_citation_set_authors(cpx_citation *citation,
                                    int32_t authors,
                                    cpx_error **error);

// Frees a citation. Documents to which it was added do not need it any more.
// Null is ignored.
//
// # Safety
//
// `citation` must be null or a citation that was not freed before.
void cpx_citation_free(cpx_citation *citation);

// Starts a document.
//
// `lang` is its language, such as `de-AT`. If it is null, that of the style is
// used. `locales` are the files that `cpx_style_locales` lists, in any order.
// `format` is a `CPX_FORMAT_...`. `limits` can be null for the defaults. The
// document keeps what it needs of the style, the locales and the limits, so
// they can be freed.
//
// # Safety
//
// `style` must be a style that was not freed, `lang` null or point to
// `lang_length` bytes, `locales` point to `locale_count` locales that were not
// freed, `limits` be null or limits that were not freed, `document` be valid
// for writing, and `error` null or valid for writing.
cpx_status cpx_document_new(const cpx_style *style,
                            const char *lang,
                            size_t lang_length,
                            const cpx_locale *const *locales,
                            size_t locale_count,
                            int32_t format,
                            const cpx_limits *limits,
                            cpx_document **document,
                            cpx_error **error);

// Changes the style and the language, but keeps everything else. The next
// update renders everything again.
//
// # Safety
//
// `document` must be a document that was not freed. For the others, see
// `cpx_document_new`.
cpx_status cpx_document_set_style(cpx_document *document,
                                  const cpx_style *style,
                                  const char *lang,
                                  size_t lang_length,
                                  const cpx_locale *const *locales,
                                  size_t locale_count,
                                  cpx_error **error);

// Sets whether the variables `URL`, `DOI`, `PMID` and `PMCID` become links, in
// the citations and in the bibliography. Every link starts with `http://` or
// `https://`. Documents have none unless this is called, and
// `CPX_FORMAT_PLAIN` never has any.
//
// # Safety
//
// `document` must be a document that was not freed, and `error` null or valid
// for writing.
cpx_status cpx_document_set_links(cpx_document *document,
                                  bool links,
                                  cpx_error **error);

// Adds the references of a list. One with a known `id` replaces the old one.
// They only appear in the bibliography if they are cited or listed as uncited.
//
// # Safety
//
// `document` must be a document and `references` a list that were not freed,
// and `error` null or valid for writing.
cpx_status cpx_document_add_references(cpx_document *document,
                                       const cpx_references *references,
                                       cpx_error **error);

// The same for CSL-JSON, without a list. The limits of the document apply.
//
// # Safety
//
// `document` must be a document that was not freed, `json` must point to
// `length` bytes, and `error` must be null or valid for writing.
cpx_status cpx_document_add_json(cpx_document *document,
                                 const char *json,
                                 size_t length,
                                 cpx_error **error);

// Sets short forms for titles, places, institutions and numbers. They replace
// those from an earlier call. The JSON has a list for each jurisdiction and one
// for all others:
//
// `{"default": {"container-title": {"Journal of Biology": "J. Biol."}}}`
//
// # Safety
//
// As for `cpx_document_add_json`.
cpx_status cpx_document_set_abbreviations(cpx_document *document,
                                          const char *json,
                                          size_t length,
                                          cpx_error **error);

// Sets which versions are shown of fields that the data has in several
// languages.
//
// # Safety
//
// `document` must be a document and `languages` settings that were not freed,
// and `error` null or valid for writing.
cpx_status cpx_document_set_languages(cpx_document *document,
                                      const cpx_languages *languages,
                                      cpx_error **error);

// Removes a reference that is no longer cited.
//
// # Safety
//
// `document` must be a document that was not freed, `id` must point to `length`
// bytes, and `error` must be null or valid for writing.
cpx_status cpx_document_remove_reference(cpx_document *document,
                                         const char *id,
                                         size_t length,
                                         cpx_error **error);

// Sets the references that stand in the bibliography without a citation. They
// replace those from an earlier call.
//
// # Safety
//
// `document` must be a document that was not freed, `ids` must point to `count`
// texts and `lengths` to their `count` lengths in bytes, and `error` must be
// null or valid for writing.
cpx_status cpx_document_set_uncited(cpx_document *document,
                                    const char *const *ids,
                                    const size_t *lengths,
                                    size_t count,
                                    cpx_error **error);

// Returns how many citations the document has.
//
// # Safety
//
// `document` must be null or a document that was not freed.
size_t cpx_document_citation_count(const cpx_document *document);

// Adds a citation in front of the one with this index, or at the end if the
// index is the number of citations.
//
// # Safety
//
// `document` must be a document and `citation` a citation that were not freed,
// and `error` null or valid for writing.
cpx_status cpx_document_insert_citation(cpx_document *document,
                                        size_t index,
                                        const cpx_citation *citation,
                                        cpx_error **error);

// Adds a citation at the end.
//
// # Safety
//
// As for `cpx_document_insert_citation`.
cpx_status cpx_document_push_citation(cpx_document *document,
                                      const cpx_citation *citation,
                                      cpx_error **error);

// Puts another citation at the place of the one with this index.
//
// # Safety
//
// As for `cpx_document_insert_citation`.
cpx_status cpx_document_replace_citation(cpx_document *document,
                                         size_t index,
                                         const cpx_citation *citation,
                                         cpx_error **error);

// Removes a citation.
//
// # Safety
//
// `document` must be a document that was not freed, and `error` null or valid
// for writing.
cpx_status cpx_document_remove_citation(cpx_document *document,
                                        size_t index,
                                        cpx_error **error);

// Moves a citation, so that it has the index `to` afterwards.
//
// # Safety
//
// As for `cpx_document_remove_citation`.
cpx_status cpx_document_move_citation(cpx_document *document,
                                      size_t from,
                                      size_t to,
                                      cpx_error **error);

// Changes the number of the note in which a citation stands.
//
// # Safety
//
// As for `cpx_document_remove_citation`.
cpx_status cpx_document_set_note(cpx_document *document,
                                 size_t index,
                                 uint32_t note,
                                 cpx_error **error);

// Renders everything that has changed since the last update. `changes` says
// what has a new text, and can be null.
//
// If one citation or entry exceeds a limit, the error names it, and all texts
// stay as they were. The document can be used again after the cause is
// corrected.
//
// # Safety
//
// `document` must be a document that was not freed, and `changes` and `error`
// null or valid for writing.
cpx_status cpx_document_update(cpx_document *document,
                               cpx_changes **changes,
                               cpx_error **error);

// Returns the text of a citation as of the last update, or null if it has none
// yet. It belongs to the document and stays valid until the next change.
//
// # Safety
//
// `document` must be null or a document that was not freed, and `length` null
// or valid for writing.
const char *cpx_document_citation(const cpx_document *document,
                                  size_t index,
                                  size_t *length);

// Lists the texts of all citations as of the last update.
//
// # Safety
//
// `document` must be a document that was not freed, `texts` valid for writing,
// and `error` null or valid for writing.
cpx_status cpx_document_citations(const cpx_document *document,
                                  cpx_texts **texts,
                                  cpx_error **error);

// Lists the entries of the bibliography as of the last update. There are none
// if the style has no bibliography. `ids` gets the `id` of the reference for
// each entry. Either list can be null.
//
// # Safety
//
// `document` must be a document that was not freed, and `ids`, `texts` and
// `error` null or valid for writing.
cpx_status cpx_document_bibliography(const cpx_document *document,
                                     cpx_texts **ids,
                                     cpx_texts **texts,
                                     cpx_error **error);

// Gives what stands in the left margin of each entry of the bibliography, for
// example `[1] `, without any markup. A label is empty if the style has no such
// part. The longest one tells how wide the column has to be. The texts of the
// entries contain them as well.
//
// # Safety
//
// `document` must be a document that was not freed, `labels` valid for
// writing, and `error` null or valid for writing.
cpx_status cpx_document_labels(const cpx_document *document,
                               cpx_texts **labels,
                               cpx_error **error);

// Renders each reference of a list as if it were the only one in a document
// that cites it once, for example for the results of a search. Only the style
// and the settings of the document count. It does not get the references, and
// those that it has make no difference.
//
// Each list has one text for each reference, in the same order: a citation,
// the entry of the bibliography, the label as in `cpx_document_labels`, and
// what is wrong. That is empty, except for a reference that exceeds a limit,
// which has no other texts. Pass null for a list that you do not need. Without
// `errors`, such a reference makes the whole call fail with `CPX_ERROR_LIMIT`.
//
// # Safety
//
// `document` must be a document and `references` a list that were not freed,
// and `citations`, `entries`, `labels`, `errors` and `error` null or valid for
// writing.
cpx_status cpx_document_render_each(cpx_document *document,
                                    const cpx_references *references,
                                    cpx_texts **citations,
                                    cpx_texts **entries,
                                    cpx_texts **labels,
                                    cpx_texts **errors,
                                    cpx_error **error);

// The same for CSL-JSON, without a list. The limits of the document apply.
//
// # Safety
//
// `document` must be a document that was not freed, `json` must point to
// `length` bytes, and `citations`, `entries`, `labels`, `errors` and `error`
// must be null or valid for writing.
cpx_status cpx_document_render_each_json(cpx_document *document,
                                         const char *json,
                                         size_t length,
                                         cpx_texts **citations,
                                         cpx_texts **entries,
                                         cpx_texts **labels,
                                         cpx_texts **errors,
                                         cpx_error **error);

// Renders a citation without adding it to the document, for example for a
// preview. The references must belong to the bibliography since the last
// update. The list has one text.
//
// # Safety
//
// `document` must be a document and `citation` a citation that were not freed,
// `text` valid for writing, and `error` null or valid for writing.
cpx_status cpx_document_render_citation(cpx_document *document,
                                        const cpx_citation *citation,
                                        cpx_texts **text,
                                        cpx_error **error);

// Frees a document. Null is ignored.
//
// # Safety
//
// `document` must be null or a document that was not freed before.
void cpx_document_free(cpx_document *document);

// Returns the status with which the function failed.
//
// # Safety
//
// `error` must be null or an error that was not freed.
cpx_status cpx_error_status(const cpx_error *error);

// Returns an explanation in English. It belongs to the error.
//
// # Safety
//
// `error` must be null or an error that was not freed, and `length` null or
// valid for writing.
const char *cpx_error_message(const cpx_error *error, size_t *length);

// Finds the byte of the input at which the error is. Returns false if the
// error has no such place, and then leaves `offset` as it is.
//
// # Safety
//
// `error` must be null or an error that was not freed, and `offset` null or
// valid for writing.
bool cpx_error_offset(const cpx_error *error, size_t *offset);

// Frees an error. Null is ignored.
//
// # Safety
//
// `error` must be null or an error that was not freed before.
void cpx_error_free(cpx_error *error);

// Returns settings that only show the original. Free them with
// `cpx_languages_free`.
cpx_languages *cpx_languages_new(void);

// Adds the tag of a language, such as `ja-alalc97` or `en`, for one of the
// versions `CPX_VERSION_...` except the original. The preferred one comes
// first.
//
// # Safety
//
// `languages` must be settings that were not freed, `tag` must point to
// `length` bytes, and `error` must be null or valid for writing.
cpx_status cpx_languages_add(cpx_languages *languages,
                             int32_t version,
                             const char *tag,
                             size_t length,
                             cpx_error **error);

// Sets the main version for some fields, which are `CPX_FIELDS_...`. The
// original takes its place if the data does not have it.
//
// # Safety
//
// `languages` must be settings that were not freed, and `error` null or valid
// for writing.
cpx_status cpx_languages_set_main(cpx_languages *languages,
                                  int32_t fields,
                                  int32_t version,
                                  cpx_error **error);

// Shows another version behind the main one, with a text in front of it and
// one behind it, such as `" ["` and `"]"`.
//
// # Safety
//
// `languages` must be settings that were not freed, the texts must point to as
// many bytes as their lengths say, and `error` must be null or valid for
// writing.
cpx_status cpx_languages_show(cpx_languages *languages,
                              int32_t fields,
                              int32_t version,
                              const char *prefix,
                              size_t prefix_length,
                              const char *suffix,
                              size_t suffix_length,
                              cpx_error **error);

// Frees settings. Documents with these settings do not need them any more. Null
// is ignored.
//
// # Safety
//
// `languages` must be null or settings that were not freed before.
void cpx_languages_free(cpx_languages *languages);

// Returns the default limits, to change some of them. Free them with
// `cpx_limits_free`.
cpx_limits *cpx_limits_new(void);

// Sets one of the limits, which is a `CPX_LIMIT_...`.
//
// # Safety
//
// `limits` must be limits that were not freed, and `error` null or valid for
// writing.
cpx_status cpx_limits_set(cpx_limits *limits,
                          int32_t which,
                          size_t value,
                          cpx_error **error);

// Returns one of the limits, or zero if there is none with this number. Null
// stands for the default limits.
//
// # Safety
//
// `limits` must be null or limits that were not freed.
size_t cpx_limits_get(const cpx_limits *limits, int32_t which);

// Frees limits. Null is ignored.
//
// # Safety
//
// `limits` must be null or limits that were not freed before.
void cpx_limits_free(cpx_limits *limits);

// Reads a locale file. `limits` can be null for the defaults.
//
// # Safety
//
// `xml` must point to `length` bytes, `limits` must be null or limits that were
// not freed, `locale` must be valid for writing, and `error` null or valid for
// writing.
cpx_status cpx_locale_parse(const char *xml,
                            size_t length,
                            const cpx_limits *limits,
                            cpx_locale **locale,
                            cpx_error **error);

// Returns the language, such as `de-AT`, or null if the file has none. It
// belongs to the locale.
//
// # Safety
//
// `locale` must be null or a locale that was not freed, and `length` null or
// valid for writing.
const char *cpx_locale_lang(const cpx_locale *locale, size_t *length);

// Frees a locale. Documents that were made with it do not need it any more.
// Null is ignored.
//
// # Safety
//
// `locale` must be null or a locale that was not freed before.
void cpx_locale_free(cpx_locale *locale);

// Reads a CSL-JSON array of references, or a single one. `limits` can be null
// for the defaults.
//
// Values that make no sense for their variable are left out. Malformed JSON
// and references without an `id` are errors.
//
// # Safety
//
// `json` must point to `length` bytes, `limits` must be null or limits that
// were not freed, `references` must be valid for writing, and `error` null or
// valid for writing.
cpx_status cpx_references_parse(const char *json,
                                size_t length,
                                const cpx_limits *limits,
                                cpx_references **references,
                                cpx_error **error);

// Returns an empty list, to fill it with `cpx_references_add`. `limits` can be
// null for the defaults. Free it with `cpx_references_free`.
//
// # Safety
//
// `limits` must be null or limits that were not freed.
cpx_references *cpx_references_new(const cpx_limits *limits);

// Adds a copy of a reference to a list. It can be changed and added again.
//
// # Safety
//
// `references` must be a list and `reference` a reference that were not freed,
// and `error` null or valid for writing.
cpx_status cpx_references_add(cpx_references *references,
                              const cpx_reference *reference,
                              cpx_error **error);

// Lists the `id` of each reference. Cites name references by it.
//
// # Safety
//
// `references` must be a list that was not freed, `ids` valid for writing, and
// `error` null or valid for writing.
cpx_status cpx_references_ids(const cpx_references *references,
                              cpx_texts **ids,
                              cpx_error **error);

// Frees a list. Documents to which it was added do not need it any more. Null
// is ignored.
//
// # Safety
//
// `references` must be null or a list that was not freed before.
void cpx_references_free(cpx_references *references);

// Starts a reference with its `id` and its type, such as `article-journal`.
//
// # Safety
//
// `id` and `item_type` must point to as many bytes as their lengths say,
// `reference` must be valid for writing, and `error` null or valid for writing.
cpx_status cpx_reference_new(const char *id,
                             size_t id_length,
                             const char *item_type,
                             size_t item_type_length,
                             cpx_reference **reference,
                             cpx_error **error);

// Sets a variable of CSL-JSON, such as `title` or `volume`, to a text. This
// replaces its old value. Dates can be written as `2020-05-17`, `2020/2021` or
// `~2020`; any other text is shown as it is.
//
// As in CSL-JSON, a variable that CSL does not know has no effect.
//
// # Safety
//
// `reference` must be a reference that was not freed, `variable` and `value`
// must point to as many bytes as their lengths say, and `error` must be null or
// valid for writing.
cpx_status cpx_reference_set(cpx_reference *reference,
                             const char *variable,
                             size_t variable_length,
                             const char *value,
                             size_t value_length,
                             cpx_error **error);

// Sets a variable such as `issued` to a date. A month or day of zero is not
// known. Months from 13 to 16 are the seasons from spring to winter. Years
// before Christ are negative.
//
// # Safety
//
// As for `cpx_reference_set`.
cpx_status cpx_reference_set_date(cpx_reference *reference,
                                  const char *variable,
                                  size_t variable_length,
                                  int32_t year,
                                  int32_t month,
                                  int32_t day,
                                  cpx_error **error);

// Sets the end of a date, which must have been set before. A year of zero means
// that the range has not ended yet.
//
// # Safety
//
// As for `cpx_reference_set`.
cpx_status cpx_reference_set_date_end(cpx_reference *reference,
                                      const char *variable,
                                      size_t variable_length,
                                      int32_t year,
                                      int32_t month,
                                      int32_t day,
                                      cpx_error **error);

// Adds a person to a variable such as `author`. Either name can be empty.
//
// # Safety
//
// `reference` must be a reference that was not freed, the texts must point to
// as many bytes as their lengths say, and `error` must be null or valid for
// writing.
cpx_status cpx_reference_add_name(cpx_reference *reference,
                                  const char *variable,
                                  size_t variable_length,
                                  const char *family,
                                  size_t family_length,
                                  const char *given,
                                  size_t given_length,
                                  cpx_error **error);

// Adds an institution, or a person whose name must stay as it is, to a variable
// such as `author`.
//
// # Safety
//
// As for `cpx_reference_add_name`.
cpx_status cpx_reference_add_literal_name(cpx_reference *reference,
                                          const char *variable,
                                          size_t variable_length,
                                          const char *name,
                                          size_t name_length,
                                          cpx_error **error);

// Sets a further part, which is a `CPX_NAME_...`, of the name that was added
// last.
//
// # Safety
//
// `reference` must be a reference that was not freed, `value` must point to
// `length` bytes, and `error` must be null or valid for writing.
cpx_status cpx_reference_set_name_part(cpx_reference *reference,
                                       int32_t part,
                                       const char *value,
                                       size_t length,
                                       cpx_error **error);

// Frees a reference. Lists to which it was added do not need it any more. Null
// is ignored.
//
// # Safety
//
// `reference` must be null or a reference that was not freed before.
void cpx_reference_free(cpx_reference *reference);

// Takes a text of a document with `CPX_FORMAT_RUNS` apart.
//
// # Safety
//
// `data` must point to `length` bytes, `runs` must be valid for writing, and
// `error` null or valid for writing.
cpx_status cpx_runs_parse(const char *data,
                          size_t length,
                          cpx_runs **runs,
                          cpx_error **error);

// Returns the texts of the runs, without markup or escaping. The list belongs
// to the runs, so do not free it.
//
// # Safety
//
// `runs` must be null or runs that were not freed.
const cpx_texts *cpx_runs_texts(const cpx_runs *runs);

// Returns the look of each run, put together from `CPX_LOOK_...`. There are as
// many as texts. They belong to the runs.
//
// # Safety
//
// `runs` must be null or runs that were not freed.
const uint32_t *cpx_runs_looks(const cpx_runs *runs);

// Returns the target of the link to which each run belongs, or an empty text.
// There are as many as texts. The list belongs to the runs, so do not free it.
//
// # Safety
//
// `runs` must be null or runs that were not freed.
const cpx_texts *cpx_runs_links(const cpx_runs *runs);

// Frees runs. Null is ignored.
//
// # Safety
//
// `runs` must be null or runs that were not freed before.
void cpx_runs_free(cpx_runs *runs);

// Reads and compiles a style file. `limits` can be null for the defaults.
//
// Many styles for single journals only name another style. For them,
// `cpx_style_parent` returns the address of the one to load instead.
//
// # Safety
//
// `xml` must point to `length` bytes, `limits` must be null or limits that were
// not freed, `style` must be valid for writing, and `error` null or valid for
// writing.
cpx_status cpx_style_parse(const char *xml,
                           size_t length,
                           const cpx_limits *limits,
                           cpx_style **style,
                           cpx_error **error);

// Returns the identifier, usually an address. It belongs to the style.
//
// # Safety
//
// `style` must be null or a style that was not freed, and `length` null or
// valid for writing.
const char *cpx_style_id(const cpx_style *style, size_t *length);

// Returns the name for a list of styles. It belongs to the style.
//
// # Safety
//
// As for `cpx_style_id`.
const char *cpx_style_title(const cpx_style *style, size_t *length);

// Returns the identifier of the style to use instead, or null if the style can
// be used itself. It belongs to the style.
//
// # Safety
//
// As for `cpx_style_id`.
const char *cpx_style_parent(const cpx_style *style, size_t *length);

// Returns the language that the style is meant for, or null if it names none.
// It belongs to the style. If a style only names another one, pass this
// language to the document.
//
// # Safety
//
// As for `cpx_style_id`.
const char *cpx_style_default_locale(const cpx_style *style, size_t *length);

// Whether citations belong into footnotes or endnotes.
//
// # Safety
//
// `style` must be null or a style that was not freed.
bool cpx_style_uses_notes(const cpx_style *style);

// Whether the style has a bibliography at all.
//
// # Safety
//
// `style` must be null or a style that was not freed.
bool cpx_style_has_bibliography(const cpx_style *style);

// Whether all lines of a bibliography entry but the first are indented. The
// program that lays out the entries has to do this, and also what the next
// three functions tell.
//
// # Safety
//
// `style` must be null or a style that was not freed.
bool cpx_style_hanging_indent(const cpx_style *style);

// The space between two bibliography entries, as a multiple of the height of a
// line. One if the style does not say it.
//
// # Safety
//
// `style` must be null or a style that was not freed.
uint32_t cpx_style_entry_spacing(const cpx_style *style);

// The distance of the lines in the bibliography, as a multiple of the height of
// a line. One if the style does not say it.
//
// # Safety
//
// `style` must be null or a style that was not freed.
uint32_t cpx_style_line_spacing(const cpx_style *style);

// Whether the first field of a bibliography entry stands apart, and how, as one
// of the constants with `CPX_SECOND_FIELD_ALIGN`.
//
// # Safety
//
// `style` must be null or a style that was not freed.
int32_t cpx_style_second_field_align(const cpx_style *style);

// Lists the languages of the locale files that a document needs, the most
// important one first. A file that is missing only makes its terms fall back to
// the next one. The codes are safe to use in file names.
//
// `lang` is the language of the document. If it is null, that of the style is
// used.
//
// # Safety
//
// `style` must be a style that was not freed, `lang` null or point to
// `lang_length` bytes, `locales` valid for writing, and `error` null or valid
// for writing.
cpx_status cpx_style_locales(const cpx_style *style,
                             const char *lang,
                             size_t lang_length,
                             cpx_texts **locales,
                             cpx_error **error);

// Lists problems that do not keep the style from working, such as variables
// that this version does not know. A style that only names its parent has none.
//
// # Safety
//
// `style` must be a style that was not freed, `warnings` valid for writing, and
// `error` null or valid for writing.
cpx_status cpx_style_warnings(const cpx_style *style,
                              cpx_texts **warnings,
                              cpx_error **error);

// CSL-M: lists the names of the modules that could hold the rules for these
// references and were not added yet, such as `us+ny`. The published ones are in
// files such as `juris-us+ny.csl`. Load those that exist, pass them to
// `cpx_style_add_module`, and ask again, because a module can refer to another
// one. A missing module is no error. The names are safe to use in file names.
//
// # Safety
//
// `references` must be a list that was not freed, and `names` valid for
// writing. For the others, see `cpx_style_locales`.
cpx_status cpx_style_modules(const cpx_style *style,
                             const char *lang,
                             size_t lang_length,
                             const cpx_references *references,
                             cpx_texts **names,
                             cpx_error **error);

// CSL-M: adds the module with one of the names from `cpx_style_modules`. If
// this fails, the style works as before. Documents only use it after
// `cpx_document_set_style`.
//
// This changes the handle, so no other thread may use it meanwhile. Add modules
// to a copy if the style is shared.
//
// # Safety
//
// `style` must be a style that was not freed, `name` and `xml` must point to as
// many bytes as their lengths say, `limits` must be null or limits that were
// not freed, and `error` null or valid for writing.
cpx_status cpx_style_add_module(cpx_style *style,
                                const char *name,
                                size_t name_length,
                                const char *xml,
                                size_t xml_length,
                                const cpx_limits *limits,
                                cpx_error **error);

// Returns another handle for the same style, or null for null. This takes no
// time, because both share the content until one of them changes.
//
// # Safety
//
// `style` must be null or a style that was not freed.
cpx_style *cpx_style_copy(const cpx_style *style);

// Frees a style. Documents that use it keep what they need. Null is ignored.
//
// # Safety
//
// `style` must be null or a style that was not freed before.
void cpx_style_free(cpx_style *style);

// Returns the number of texts.
//
// # Safety
//
// `texts` must be null or a list that was not freed.
size_t cpx_texts_count(const cpx_texts *texts);

// Returns one of the texts, or null if the index is too large. It belongs to
// the list.
//
// # Safety
//
// `texts` must be null or a list that was not freed, and `length` null or
// valid for writing.
const char *cpx_texts_get(const cpx_texts *texts, size_t index, size_t *length);

// Returns all texts in one piece, without anything between them. They belong
// to the list.
//
// # Safety
//
// `texts` must be null or a list that was not freed, and `length` null or
// valid for writing.
const char *cpx_texts_data(const cpx_texts *texts, size_t *length);

// Returns where each text starts in the data. There is one number more than
// there are texts, which is the end of the last one. They belong to the list.
//
// # Safety
//
// `texts` must be null or a list that was not freed.
const size_t *cpx_texts_offsets(const cpx_texts *texts);

// Frees a list. Null is ignored.
//
// # Safety
//
// `texts` must be null or a list that was not freed before, and that does not
// belong to another handle.
void cpx_texts_free(cpx_texts *texts);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* CITEPROCX_H */
