/* The module, its configuration, and what all other parts need. */

#include "php_citeprocx.h"

#include "ext/json/php_json.h"
#include "ext/spl/spl_exceptions.h"
#include "ext/standard/info.h"
#include "php_ini.h"
#include "zend_exceptions.h"
#include "zend_interfaces.h"

#include "citeprocx_arginfo.h"

ZEND_DECLARE_MODULE_GLOBALS(citeprocx)

static zend_class_entry *ce_exception, *ce_syntax, *ce_limit;
zend_class_entry *citeprocx_ce_invalid;

/* In the order of the constants in the C interface. */
static const char *const LIMITS[CITEPROCX_LIMITS] = {
	"xml_bytes",
	"xml_elements",
	"xml_depth",
	"macro_depth",
	"json_bytes",
	"json_depth",
	"references",
	"render_steps",
	"average_render_steps",
	"disambiguation_steps",
	"average_disambiguation_steps",
	"output_bytes",
	"document_bytes",
};

#define LIMIT(name, which) \
	STD_PHP_INI_ENTRY("citeprocx." name, "0", PHP_INI_ALL, OnUpdateLongGEZero, limits[which], \
		zend_citeprocx_globals, citeprocx_globals)

PHP_INI_BEGIN()
	STD_PHP_INI_ENTRY("citeprocx.cache_size", "16M", PHP_INI_SYSTEM, OnUpdateLongGEZero, cache_size,
		zend_citeprocx_globals, citeprocx_globals)
	LIMIT("xml_bytes", CPX_LIMIT_XML_BYTES)
	LIMIT("xml_elements", CPX_LIMIT_XML_ELEMENTS)
	LIMIT("xml_depth", CPX_LIMIT_XML_DEPTH)
	LIMIT("macro_depth", CPX_LIMIT_MACRO_DEPTH)
	LIMIT("json_bytes", CPX_LIMIT_JSON_BYTES)
	LIMIT("json_depth", CPX_LIMIT_JSON_DEPTH)
	LIMIT("references", CPX_LIMIT_REFERENCES)
	LIMIT("render_steps", CPX_LIMIT_RENDER_STEPS)
	LIMIT("average_render_steps", CPX_LIMIT_AVERAGE_RENDER_STEPS)
	LIMIT("disambiguation_steps", CPX_LIMIT_DISAMBIGUATION_STEPS)
	LIMIT("average_disambiguation_steps", CPX_LIMIT_AVERAGE_DISAMBIGUATION_STEPS)
	LIMIT("output_bytes", CPX_LIMIT_OUTPUT_BYTES)
	LIMIT("document_bytes", CPX_LIMIT_DOCUMENT_BYTES)
PHP_INI_END()

/* Remembers a new handle until citeprocx_drop. Returns it. */
void *citeprocx_hold(citeprocx_kind kind, void *handle)
{
	uint32_t count = CITEPROCX_G(held_count);
	/* One call needs up to six places. More are only taken after such a jump, if
	 * functions that run at the end of the request fail in the same way. */
	if (UNEXPECTED(count >= sizeof(CITEPROCX_G(held)) / sizeof(CITEPROCX_G(held)[0]))) {
		zend_error_noreturn(E_ERROR, "citeprocx has too many objects");
	}
	CITEPROCX_G(held)[count].kind = kind;
	CITEPROCX_G(held)[count].handle = handle;
	CITEPROCX_G(held_count) = count + 1;
	return handle;
}

/* Frees the last handles until there are only so many. */
void citeprocx_drop(uint32_t count)
{
	while (CITEPROCX_G(held_count) > count) {
		uint32_t last = --CITEPROCX_G(held_count);
		void *handle = CITEPROCX_G(held)[last].handle;
		switch (CITEPROCX_G(held)[last].kind) {
			case HELD_CHANGES: cpx_changes_free(handle); break;
			case HELD_CITATION: cpx_citation_free(handle); break;
			case HELD_DOCUMENT: cpx_document_free(handle); break;
			case HELD_ERROR: cpx_error_free(handle); break;
			case HELD_LANGUAGES: cpx_languages_free(handle); break;
			case HELD_LIMITS: cpx_limits_free(handle); break;
			case HELD_REFERENCES: cpx_references_free(handle); break;
			case HELD_RUNS: cpx_runs_free(handle); break;
			case HELD_TEXTS: cpx_texts_free(handle); break;
		}
	}
}

/* Throws an exception if a function failed, and frees the error. This takes the address
 * of the error because the call that sets it can be the first argument: C does not say
 * which one it evaluates first. */
bool citeprocx_ok(cpx_status status, cpx_error *const *place)
{
	if (EXPECTED(status == CPX_OK)) {
		return true;
	}
	cpx_error *error = *place;
	uint32_t count = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_ERROR, error);
	size_t length = 0, offset = 0;
	const char *text = cpx_error_message(error, &length);
	bool has_offset = cpx_error_offset(error, &offset);
	int shown = length > INT_MAX ? INT_MAX : (int) length;
	if (status == CPX_ERROR_ARGUMENT) {
		zend_value_error("%.*s", shown, text);
	} else if (status != CPX_ERROR_SYNTAX && status != CPX_ERROR_INVALID
			&& status != CPX_ERROR_LIMIT) {
		zend_throw_error(NULL, "%.*s", shown, text);
	} else {
		zend_class_entry *class = status == CPX_ERROR_SYNTAX ? ce_syntax
			: status == CPX_ERROR_INVALID ? citeprocx_ce_invalid : ce_limit;
		zend_object *exception = has_offset
			? zend_throw_exception_ex(class, 0, "%.*s (byte %zu)", shown, text, offset)
			: zend_throw_exception_ex(class, 0, "%.*s", shown, text);
		zval value;
		if (has_offset) {
			ZVAL_LONG(&value, (zend_long) offset);
		} else {
			ZVAL_NULL(&value);
		}
		zend_update_property(ce_exception, exception, ZEND_STRL("offset"), &value);
	}
	citeprocx_drop(count);
	return false;
}

/* Makes an exception without throwing it. Takes over the message. */
void citeprocx_new_limit_error(zval *object, zend_string *message)
{
	zval value;
	object_init_ex(object, ce_limit);
	ZVAL_STR(&value, message);
	zend_update_property(zend_ce_exception, Z_OBJ_P(object), ZEND_STRL("message"), &value);
	zval_ptr_dtor(&value);
	ZVAL_NULL(&value);
	zend_update_property(ce_exception, Z_OBJ_P(object), ZEND_STRL("offset"), &value);
}

/* Copies one text. */
zend_string *citeprocx_text(const cpx_texts *texts, size_t index)
{
	const size_t *ends = cpx_texts_offsets(texts);
	return zend_string_init_fast(
		cpx_texts_data(texts, NULL) + ends[index], ends[index + 1] - ends[index]);
}

/* Copies all texts into a new array. */
void citeprocx_list(const cpx_texts *texts, zval *list)
{
	size_t count = cpx_texts_count(texts);
	const size_t *ends = cpx_texts_offsets(texts);
	const char *data = cpx_texts_data(texts, NULL);
	array_init_size(list, (uint32_t) count);
	zend_hash_real_init_packed(Z_ARRVAL_P(list));
	ZEND_HASH_FILL_PACKED(Z_ARRVAL_P(list)) {
		for (size_t i = 0; i < count && !CITEPROCX_MUST_STOP(); i++) {
			ZEND_HASH_FILL_SET_STR(zend_string_init_fast(data + ends[i], ends[i + 1] - ends[i]));
			ZEND_HASH_FILL_NEXT();
		}
	} ZEND_HASH_FILL_END();
}

/* Reads an array with the names of limits. Throws if one is wrong. */
bool citeprocx_read_limits(HashTable *given, uint32_t argument, citeprocx_limits *limits)
{
	limits->are_default = true;
	for (int i = 0; i < CITEPROCX_LIMITS; i++) {
		limits->values[i] = (size_t) CITEPROCX_G(limits)[i];
		if (limits->values[i] != 0) {
			limits->are_default = false;
		}
	}
	if (given == NULL) {
		return true;
	}
	zend_string *name;
	zval *value;
	ZEND_HASH_FOREACH_STR_KEY_VAL(given, name, value) {
		int which = 0;
		ZVAL_DEREF(value);
		while (which < CITEPROCX_LIMITS && !(name && zend_string_equals_cstr(name, LIMITS[which],
				strlen(LIMITS[which])))) {
			which++;
		}
		if (which == CITEPROCX_LIMITS) {
			zend_argument_value_error(argument, "contains an unknown limit \"%s\"",
				name ? ZSTR_VAL(name) : "");
			return false;
		}
		if (Z_TYPE_P(value) != IS_LONG || Z_LVAL_P(value) < 0) {
			zend_argument_value_error(argument, "must contain natural numbers, but not for \"%s\"",
				LIMITS[which]);
			return false;
		}
		limits->values[which] = (size_t) Z_LVAL_P(value);
		/* Zero is a limit here, although it is none in the configuration. */
		if (limits->values[which] == 0) {
			zend_argument_value_error(argument, "must be greater than 0 for \"%s\"", LIMITS[which]);
			return false;
		}
		limits->are_default = false;
	} ZEND_HASH_FOREACH_END();
	return true;
}

/* Makes a handle and holds it. It is null for the defaults. */
cpx_limits *citeprocx_new_limits(const citeprocx_limits *limits)
{
	if (limits->are_default) {
		return NULL;
	}
	cpx_limits *handle = citeprocx_hold(HELD_LIMITS, cpx_limits_new());
	for (int i = 0; i < CITEPROCX_LIMITS; i++) {
		if (limits->values[i] != 0) {
			/* It can only fail for unknown limits. */
			cpx_limits_set(handle, i, limits->values[i], NULL);
		}
	}
	return handle;
}

/* Writes an array as JSON. This can run code of the program and throw. */
zend_string *citeprocx_json(HashTable *array, bool only_objects)
{
	zend_function *encode = zend_hash_str_find_ptr(EG(function_table), ZEND_STRL("json_encode"));
	if (encode == NULL) {
		zend_throw_error(NULL, "citeprocx needs the function json_encode");
		return NULL;
	}
	zval arguments[2], json;
	ZVAL_ARR(&arguments[0], array);
	if (GC_FLAGS(array) & GC_IMMUTABLE) {
		/* A constant, which can be in read-only memory and has no reference count. */
		Z_TYPE_INFO(arguments[0]) = IS_ARRAY;
	}
	ZVAL_LONG(&arguments[1], PHP_JSON_THROW_ON_ERROR | PHP_JSON_UNESCAPED_SLASHES
		| PHP_JSON_UNESCAPED_UNICODE | (only_objects ? PHP_JSON_FORCE_OBJECT : 0));
	ZVAL_UNDEF(&json);
	zend_call_known_function(encode, NULL, NULL, &json, 2, arguments, NULL);
	if (EG(exception) || Z_TYPE(json) != IS_STRING) {
		zval_ptr_dtor(&json);
		return NULL;
	}
	return Z_STR(json);
}

static PHP_GINIT_FUNCTION(citeprocx)
{
#if defined(COMPILE_DL_CITEPROCX) && defined(ZTS)
	ZEND_TSRMLS_CACHE_UPDATE();
#endif
	memset(citeprocx_globals, 0, sizeof(*citeprocx_globals));
}

static PHP_MINIT_FUNCTION(citeprocx)
{
	if (cpx_abi_version() != CPX_ABI_VERSION) {
		zend_error(E_CORE_WARNING, "citeprocx was built for another version of its library");
		return FAILURE;
	}
	REGISTER_INI_ENTRIES();
	citeprocx_cache_init();
	ce_exception = register_class_Citeprocx_Exception(spl_ce_RuntimeException);
	ce_syntax = register_class_Citeprocx_SyntaxException(ce_exception);
	citeprocx_ce_invalid = register_class_Citeprocx_InvalidException(ce_exception);
	ce_limit = register_class_Citeprocx_LimitException(ce_exception);
	citeprocx_ce_format = register_class_Citeprocx_Format();
	citeprocx_ce_second_field_align = register_class_Citeprocx_SecondFieldAlign();
	citeprocx_ce_authors = register_class_Citeprocx_Authors();
	citeprocx_ce_version = register_class_Citeprocx_Version();
	citeprocx_ce_look = register_class_Citeprocx_Look();
	citeprocx_ce_cite = register_class_Citeprocx_Cite();
	citeprocx_ce_citation = register_class_Citeprocx_Citation();
	citeprocx_ce_entry = register_class_Citeprocx_Entry();
	citeprocx_ce_rendered = register_class_Citeprocx_Rendered();
	citeprocx_ce_changes = register_class_Citeprocx_Changes();
	citeprocx_ce_run = register_class_Citeprocx_Run();
	citeprocx_ce_versions = register_class_Citeprocx_Versions();
	citeprocx_ce_languages = register_class_Citeprocx_Languages();
	zend_class_entry *locale = register_class_Citeprocx_Locale();
	citeprocx_init_style(register_class_Citeprocx_Style(), locale);
	citeprocx_init_document(register_class_Citeprocx_Document(
		zend_ce_countable, zend_ce_aggregate, zend_ce_arrayaccess));
	return SUCCESS;
}

static PHP_MSHUTDOWN_FUNCTION(citeprocx)
{
	citeprocx_cache_shutdown();
	UNREGISTER_INI_ENTRIES();
	return SUCCESS;
}

static PHP_RINIT_FUNCTION(citeprocx)
{
#if defined(COMPILE_DL_CITEPROCX) && defined(ZTS)
	ZEND_TSRMLS_CACHE_UPDATE();
#endif
	return SUCCESS;
}

static PHP_RSHUTDOWN_FUNCTION(citeprocx)
{
	citeprocx_drop(0);
	return SUCCESS;
}

static PHP_MINFO_FUNCTION(citeprocx)
{
	php_info_print_table_start();
	php_info_print_table_row(2, "Citation Style Language (citeprocx)", "enabled");
	php_info_print_table_row(2, "Version", PHP_CITEPROCX_VERSION);
	php_info_print_table_end();
	DISPLAY_INI_ENTRIES();
}

static const zend_module_dep citeprocx_dependencies[] = {
	ZEND_MOD_REQUIRED("hash")
	ZEND_MOD_REQUIRED("json")
	ZEND_MOD_REQUIRED("spl")
	ZEND_MOD_END
};

zend_module_entry citeprocx_module_entry = {
	STANDARD_MODULE_HEADER_EX,
	NULL,
	citeprocx_dependencies,
	"citeprocx",
	ext_functions,
	PHP_MINIT(citeprocx),
	PHP_MSHUTDOWN(citeprocx),
	PHP_RINIT(citeprocx),
	PHP_RSHUTDOWN(citeprocx),
	PHP_MINFO(citeprocx),
	PHP_CITEPROCX_VERSION,
	PHP_MODULE_GLOBALS(citeprocx),
	PHP_GINIT(citeprocx),
	NULL,
	NULL,
	STANDARD_MODULE_PROPERTIES_EX
};

#ifdef COMPILE_DL_CITEPROCX
#ifdef ZTS
ZEND_TSRMLS_CACHE_DEFINE()
#endif
ZEND_GET_MODULE(citeprocx)
#endif
