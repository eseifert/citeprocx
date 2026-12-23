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
#define CPX_ABI_VERSION 1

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

// Explains why a function failed.
typedef struct cpx_error cpx_error;

// Upper bounds for the input and the work it causes. They are counted in bytes
// and items, not in time, so that the same input always gives the same result.
// The defaults leave ample room above all published styles.
typedef struct cpx_limits cpx_limits;

// The terms, dates and punctuation of a language. It never changes, so any
// number of threads can use one at the same time.
typedef struct cpx_locale cpx_locale;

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

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* CITEPROCX_H */
