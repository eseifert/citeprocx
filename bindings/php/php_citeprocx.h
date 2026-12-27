/* The parts of the extension and what they share. */

#ifndef PHP_CITEPROCX_H
#define PHP_CITEPROCX_H

#ifdef HAVE_CONFIG_H
#include "config.h"
#endif

#include "php.h"
#include "citeprocx.h"

#define PHP_CITEPROCX_VERSION "0.5.0"

extern zend_module_entry citeprocx_module_entry;
#define phpext_citeprocx_ptr &citeprocx_module_entry

/* One more than the last CPX_LIMIT_... */
#define CITEPROCX_LIMITS (CPX_LIMIT_DOCUMENT_BYTES + 1)
#define CITEPROCX_KEY 32

/* What the library has made and nobody else owns yet. */
typedef enum {
	HELD_CHANGES,
	HELD_CITATION,
	HELD_DOCUMENT,
	HELD_ERROR,
	HELD_LANGUAGES,
	HELD_LIMITS,
	HELD_REFERENCES,
	HELD_RUNS,
	HELD_TEXTS,
} citeprocx_kind;

ZEND_BEGIN_MODULE_GLOBALS(citeprocx)
	zend_long cache_size;
	/* From the configuration. Zero means the default of the library. */
	zend_long limits[CITEPROCX_LIMITS];
	/* PHP leaves C functions with a jump when it runs out of memory. So handles
	 * are kept here while memory is allocated, and freed when the request ends. */
	struct {
		citeprocx_kind kind;
		void *handle;
	} held[32];
	uint32_t held_count;
ZEND_END_MODULE_GLOBALS(citeprocx)

ZEND_EXTERN_MODULE_GLOBALS(citeprocx)
#define CITEPROCX_G(v) ZEND_MODULE_GLOBALS_ACCESSOR(citeprocx, v)

#if defined(ZTS) && defined(COMPILE_DL_CITEPROCX)
ZEND_TSRMLS_CACHE_EXTERN()
#endif

/* Since 8.4, PHP reports that it is out of memory only after a C function returns, and
 * ends the process if the function takes much more. So loops over results stop. */
#ifdef ZEND_HAS_OOM
#define CITEPROCX_MUST_STOP() UNEXPECTED(ZEND_HAS_OOM())
#else
#define CITEPROCX_MUST_STOP() false
#endif

/* A style or a locale. All requests of a process share it. */
typedef struct {
	uint32_t references;
	bool is_style;
	void *handle;
	/* The size of the files, which is close to that of the compiled content. */
	size_t bytes;
	unsigned char key[CITEPROCX_KEY];
} citeprocx_shared;

typedef struct {
	citeprocx_shared *shared;
	zend_object std;
} citeprocx_compiled_object;

typedef struct {
	size_t values[CITEPROCX_LIMITS];
	bool are_default;
} citeprocx_limits;

/* citeprocx.c */
extern zend_class_entry *citeprocx_ce_invalid;
void *citeprocx_hold(citeprocx_kind kind, void *handle);
void citeprocx_drop(uint32_t count);
bool citeprocx_ok(cpx_status status, cpx_error *const *error);
void citeprocx_new_limit_error(zval *object, zend_string *message);
zend_string *citeprocx_text(const cpx_texts *texts, size_t index);
void citeprocx_list(const cpx_texts *texts, zval *list);
bool citeprocx_read_limits(HashTable *given, uint32_t argument, citeprocx_limits *limits);
cpx_limits *citeprocx_new_limits(const citeprocx_limits *limits);
zend_string *citeprocx_json(HashTable *array, bool only_objects);

/* cache.c */
void citeprocx_cache_init(void);
void citeprocx_cache_shutdown(void);
citeprocx_shared *citeprocx_cache_find(const unsigned char *key);
citeprocx_shared *citeprocx_cache_add(
	bool is_style, void *handle, size_t bytes, const unsigned char *key);
void citeprocx_shared_release(citeprocx_shared *shared);

/* style.c */
extern zend_class_entry *citeprocx_ce_style, *citeprocx_ce_locale,
	*citeprocx_ce_second_field_align;
void citeprocx_init_style(zend_class_entry *style, zend_class_entry *locale);
const cpx_style *citeprocx_style(zval *object);
const cpx_locale *citeprocx_locale(zval *object);

/* values.c */
extern zend_class_entry *citeprocx_ce_format, *citeprocx_ce_authors, *citeprocx_ce_version,
	*citeprocx_ce_look, *citeprocx_ce_cite, *citeprocx_ce_citation, *citeprocx_ce_entry,
	*citeprocx_ce_rendered, *citeprocx_ce_changes, *citeprocx_ce_run, *citeprocx_ce_versions,
	*citeprocx_ce_languages;
void citeprocx_new_value(zval *object, zend_class_entry *class, uint32_t count, zval *values);
bool citeprocx_check_note(zend_long note, uint32_t argument);
cpx_citation *citeprocx_new_citation(zval *citable, const zend_long *note, uint32_t argument);
cpx_languages *citeprocx_new_languages(zval *languages);
int32_t citeprocx_format(zend_object *format);

/* document.c */
void citeprocx_init_document(zend_class_entry *document);

#endif
