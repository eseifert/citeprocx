/* The classes Style and Locale. */

#include "php_citeprocx.h"

#include "ext/hash/php_hash.h"
#include "ext/hash/php_hash_sha.h"
#include "ext/spl/spl_exceptions.h"
#include "zend_enum.h"
#include "zend_exceptions.h"

zend_class_entry *citeprocx_ce_style, *citeprocx_ce_locale, *citeprocx_ce_second_field_align;
static zend_object_handlers handlers;

static citeprocx_compiled_object *from_object(zend_object *object)
{
	return (citeprocx_compiled_object *)
		((char *) object - offsetof(citeprocx_compiled_object, std));
}

static zend_object *create(zend_class_entry *class)
{
	citeprocx_compiled_object *object =
		zend_object_alloc(sizeof(citeprocx_compiled_object), class);
	object->shared = NULL;
	zend_object_std_init(&object->std, class);
	object_properties_init(&object->std, class);
	object->std.handlers = &handlers;
	return &object->std;
}

static void destroy(zend_object *object)
{
	citeprocx_shared *shared = from_object(object)->shared;
	if (shared != NULL) {
		citeprocx_shared_release(shared);
	}
	zend_object_std_dtor(object);
}

/* The constructors are private, so there is no object without a handle. */
const cpx_style *citeprocx_style(zval *object)
{
	return from_object(Z_OBJ_P(object))->shared->handle;
}

const cpx_locale *citeprocx_locale(zval *object)
{
	return from_object(Z_OBJ_P(object))->shared->handle;
}

/* Gives a reference to the object, or destroys it if there is none because of an
 * exception. The object comes first, because PHP can run out of memory there. */
static void finish(zval *object, citeprocx_shared *shared)
{
	if (shared == NULL) {
		zval_ptr_dtor(object);
		ZVAL_NULL(object);
		return;
	}
	from_object(Z_OBJ_P(object))->shared = shared;
}

/* Another separation of the texts gives another key, because of the lengths. */
static void add_to_key(PHP_SHA256_CTX *context, const void *data, size_t length)
{
	PHP_SHA256Update(context, (const unsigned char *) &length, sizeof(length));
	PHP_SHA256Update(context, data, length);
}

static void start_key(PHP_SHA256_CTX *context, const char *kind, const citeprocx_limits *limits)
{
	PHP_SHA256Init(context);
	add_to_key(context, kind, strlen(kind));
	add_to_key(context, limits->values, sizeof(limits->values));
}

static void parse(zval *object, bool is_style, zend_string *xml, const citeprocx_limits *limits)
{
	object_init_ex(object, is_style ? citeprocx_ce_style : citeprocx_ce_locale);
	PHP_SHA256_CTX context;
	unsigned char key[CITEPROCX_KEY];
	start_key(&context, is_style ? "style" : "locale", limits);
	add_to_key(&context, ZSTR_VAL(xml), ZSTR_LEN(xml));
	PHP_SHA256Final(key, &context);

	citeprocx_shared *shared = citeprocx_cache_find(key);
	if (shared == NULL) {
		uint32_t held = CITEPROCX_G(held_count);
		cpx_limits *raw = citeprocx_new_limits(limits);
		cpx_error *error = NULL;
		cpx_style *style = NULL;
		cpx_locale *locale = NULL;
		cpx_status status = is_style
			? cpx_style_parse(ZSTR_VAL(xml), ZSTR_LEN(xml), raw, &style, &error)
			: cpx_locale_parse(ZSTR_VAL(xml), ZSTR_LEN(xml), raw, &locale, &error);
		citeprocx_drop(held);
		if (citeprocx_ok(status, &error)) {
			void *handle = is_style ? (void *) style : (void *) locale;
			shared = citeprocx_cache_add(is_style, handle, ZSTR_LEN(xml), key);
		}
	}
	finish(object, shared);
}

static void parse_method(INTERNAL_FUNCTION_PARAMETERS, bool is_style)
{
	zend_string *xml;
	HashTable *given = NULL;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_STR(xml)
		Z_PARAM_OPTIONAL
		Z_PARAM_ARRAY_HT(given)
	ZEND_PARSE_PARAMETERS_END();
	citeprocx_limits limits;
	if (citeprocx_read_limits(given, 2, &limits)) {
		parse(return_value, is_style, xml, &limits);
	}
}

static void from_file_method(INTERNAL_FUNCTION_PARAMETERS, bool is_style)
{
	zend_string *path;
	HashTable *given = NULL;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_PATH_STR(path)
		Z_PARAM_OPTIONAL
		Z_PARAM_ARRAY_HT(given)
	ZEND_PARSE_PARAMETERS_END();
	citeprocx_limits limits;
	if (!citeprocx_read_limits(given, 2, &limits)) {
		return;
	}

	/* A warning about the file becomes an exception. */
	zend_error_handling handling;
	zend_replace_error_handling(EH_THROW, spl_ce_RuntimeException, &handling);
	php_stream *stream = php_stream_open_wrapper(ZSTR_VAL(path), "rb", REPORT_ERRORS, NULL);
	zend_string *xml = NULL;
	if (stream != NULL) {
		xml = php_stream_copy_to_mem(stream, PHP_STREAM_COPY_ALL, 0);
		php_stream_close(stream);
	}
	zend_restore_error_handling(&handling);
	if (xml != NULL && !EG(exception)) {
		parse(return_value, is_style, xml, &limits);
	} else if (!EG(exception)) {
		zend_throw_exception_ex(spl_ce_RuntimeException, 0, "%s cannot be read", ZSTR_VAL(path));
	}
	if (xml != NULL) {
		zend_string_release(xml);
	}
}

ZEND_METHOD(Citeprocx_Style, __construct)
{
	ZEND_PARSE_PARAMETERS_NONE();
}

ZEND_METHOD(Citeprocx_Locale, __construct)
{
	ZEND_PARSE_PARAMETERS_NONE();
}

ZEND_METHOD(Citeprocx_Style, parse)
{
	parse_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, true);
}

ZEND_METHOD(Citeprocx_Locale, parse)
{
	parse_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, false);
}

ZEND_METHOD(Citeprocx_Style, fromFile)
{
	from_file_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, true);
}

ZEND_METHOD(Citeprocx_Locale, fromFile)
{
	from_file_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, false);
}

ZEND_METHOD(Citeprocx_Locale, lang)
{
	ZEND_PARSE_PARAMETERS_NONE();
	size_t length;
	const char *text = cpx_locale_lang(citeprocx_locale(ZEND_THIS), &length);
	if (text == NULL) {
		RETURN_NULL();
	}
	RETURN_STRINGL(text, length);
}

static void text_method(
	INTERNAL_FUNCTION_PARAMETERS, const char *(*read)(const cpx_style *, size_t *), bool can_be_null)
{
	ZEND_PARSE_PARAMETERS_NONE();
	size_t length;
	const char *text = read(citeprocx_style(ZEND_THIS), &length);
	if (text == NULL) {
		if (can_be_null) {
			RETURN_NULL();
		}
		RETURN_EMPTY_STRING();
	}
	RETURN_STRINGL(text, length);
}

ZEND_METHOD(Citeprocx_Style, id)
{
	text_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_style_id, false);
}

ZEND_METHOD(Citeprocx_Style, title)
{
	text_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_style_title, false);
}

ZEND_METHOD(Citeprocx_Style, parent)
{
	text_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_style_parent, true);
}

ZEND_METHOD(Citeprocx_Style, defaultLocale)
{
	text_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_style_default_locale, true);
}

ZEND_METHOD(Citeprocx_Style, usesNotes)
{
	ZEND_PARSE_PARAMETERS_NONE();
	RETURN_BOOL(cpx_style_uses_notes(citeprocx_style(ZEND_THIS)));
}

ZEND_METHOD(Citeprocx_Style, hasBibliography)
{
	ZEND_PARSE_PARAMETERS_NONE();
	RETURN_BOOL(cpx_style_has_bibliography(citeprocx_style(ZEND_THIS)));
}

ZEND_METHOD(Citeprocx_Style, hangingIndent)
{
	ZEND_PARSE_PARAMETERS_NONE();
	RETURN_BOOL(cpx_style_hanging_indent(citeprocx_style(ZEND_THIS)));
}

ZEND_METHOD(Citeprocx_Style, entrySpacing)
{
	ZEND_PARSE_PARAMETERS_NONE();
	RETURN_LONG(cpx_style_entry_spacing(citeprocx_style(ZEND_THIS)));
}

ZEND_METHOD(Citeprocx_Style, lineSpacing)
{
	ZEND_PARSE_PARAMETERS_NONE();
	RETURN_LONG(cpx_style_line_spacing(citeprocx_style(ZEND_THIS)));
}

ZEND_METHOD(Citeprocx_Style, secondFieldAlign)
{
	ZEND_PARSE_PARAMETERS_NONE();
	switch (cpx_style_second_field_align(citeprocx_style(ZEND_THIS))) {
		case CPX_SECOND_FIELD_ALIGN_FLUSH:
			RETURN_OBJ_COPY(zend_enum_get_case_cstr(citeprocx_ce_second_field_align, "Flush"));
		case CPX_SECOND_FIELD_ALIGN_MARGIN:
			RETURN_OBJ_COPY(zend_enum_get_case_cstr(citeprocx_ce_second_field_align, "Margin"));
		default:
			RETURN_NULL();
	}
}

/* Returns the texts of a new list or throws. */
static void return_texts(zval *return_value, cpx_status status, cpx_texts *texts, cpx_error *error)
{
	if (citeprocx_ok(status, &error)) {
		uint32_t held = CITEPROCX_G(held_count);
		citeprocx_list(citeprocx_hold(HELD_TEXTS, texts), return_value);
		citeprocx_drop(held);
	}
}

ZEND_METHOD(Citeprocx_Style, warnings)
{
	ZEND_PARSE_PARAMETERS_NONE();
	cpx_texts *texts = NULL;
	cpx_error *error = NULL;
	cpx_status status = cpx_style_warnings(citeprocx_style(ZEND_THIS), &texts, &error);
	return_texts(return_value, status, texts, error);
}

ZEND_METHOD(Citeprocx_Style, locales)
{
	char *lang = NULL;
	size_t length = 0;
	ZEND_PARSE_PARAMETERS_START(0, 1)
		Z_PARAM_OPTIONAL
		Z_PARAM_STRING_OR_NULL(lang, length)
	ZEND_PARSE_PARAMETERS_END();
	cpx_texts *texts = NULL;
	cpx_error *error = NULL;
	cpx_status status =
		cpx_style_locales(citeprocx_style(ZEND_THIS), lang, length, &texts, &error);
	return_texts(return_value, status, texts, error);
}

ZEND_METHOD(Citeprocx_Style, modules)
{
	HashTable *array;
	zend_string *json;
	char *lang = NULL;
	size_t length = 0;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_ARRAY_HT_OR_STR(array, json)
		Z_PARAM_OPTIONAL
		Z_PARAM_STRING_OR_NULL(lang, length)
	ZEND_PARSE_PARAMETERS_END();
	zend_string *written = array != NULL ? citeprocx_json(array, false) : NULL;
	if (array != NULL && written == NULL) {
		return;
	}
	json = array != NULL ? written : json;
	uint32_t held = CITEPROCX_G(held_count);
	cpx_references *references = NULL;
	cpx_error *error = NULL;
	cpx_status status =
		cpx_references_parse(ZSTR_VAL(json), ZSTR_LEN(json), NULL, &references, &error);
	if (written != NULL) {
		zend_string_release(written);
	}
	if (citeprocx_ok(status, &error)) {
		citeprocx_hold(HELD_REFERENCES, references);
		cpx_texts *texts = NULL;
		status = cpx_style_modules(
			citeprocx_style(ZEND_THIS), lang, length, references, &texts, &error);
		return_texts(return_value, status, texts, error);
		citeprocx_drop(held);
	}
}

ZEND_METHOD(Citeprocx_Style, withModules)
{
	HashTable *modules, *given = NULL;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_ARRAY_HT(modules)
		Z_PARAM_OPTIONAL
		Z_PARAM_ARRAY_HT(given)
	ZEND_PARSE_PARAMETERS_END();
	citeprocx_limits limits;
	if (!citeprocx_read_limits(given, 2, &limits)) {
		return;
	}
	const citeprocx_shared *old = from_object(Z_OBJ_P(ZEND_THIS))->shared;

	PHP_SHA256_CTX context;
	unsigned char key[CITEPROCX_KEY];
	size_t bytes = old->bytes;
	zend_string *name;
	zval *xml;
	start_key(&context, "modules", &limits);
	add_to_key(&context, old->key, CITEPROCX_KEY);
	ZEND_HASH_FOREACH_STR_KEY_VAL(modules, name, xml) {
		ZVAL_DEREF(xml);
		if (name == NULL || Z_TYPE_P(xml) != IS_STRING) {
			zend_argument_value_error(1, "must contain strings with the names of modules as keys");
			return;
		}
		add_to_key(&context, ZSTR_VAL(name), ZSTR_LEN(name));
		add_to_key(&context, Z_STRVAL_P(xml), Z_STRLEN_P(xml));
		bytes += Z_STRLEN_P(xml);
	} ZEND_HASH_FOREACH_END();
	PHP_SHA256Final(key, &context);

	object_init_ex(return_value, citeprocx_ce_style);
	citeprocx_shared *shared = citeprocx_cache_find(key);
	if (shared == NULL) {
		uint32_t held = CITEPROCX_G(held_count);
		cpx_limits *raw = citeprocx_new_limits(&limits);
		cpx_style *style = cpx_style_copy(old->handle);
		cpx_status status = CPX_OK;
		cpx_error *error = NULL;
		ZEND_HASH_FOREACH_STR_KEY_VAL(modules, name, xml) {
			ZVAL_DEREF(xml);
			status = cpx_style_add_module(style, ZSTR_VAL(name), ZSTR_LEN(name), Z_STRVAL_P(xml),
				Z_STRLEN_P(xml), raw, &error);
			if (status != CPX_OK) {
				cpx_style_free(style);
				break;
			}
		} ZEND_HASH_FOREACH_END();
		citeprocx_drop(held);
		if (citeprocx_ok(status, &error)) {
			shared = citeprocx_cache_add(true, style, bytes, key);
		}
	}
	finish(return_value, shared);
}

/* Only citeprocx.c includes the generated file, which defines the functions that
 * register the classes. */
void citeprocx_init_style(zend_class_entry *style, zend_class_entry *locale)
{
	citeprocx_ce_style = style;
	citeprocx_ce_locale = locale;
	style->create_object = create;
	locale->create_object = create;
	memcpy(&handlers, &std_object_handlers, sizeof(handlers));
	handlers.offset = offsetof(citeprocx_compiled_object, std);
	handlers.free_obj = destroy;
	handlers.clone_obj = NULL;
}
