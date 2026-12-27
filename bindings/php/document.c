/* The class Document and the function render_bibliography. */

#include "php_citeprocx.h"

#include "ext/spl/spl_array.h"
#include "ext/spl/spl_exceptions.h"
#include "zend_exceptions.h"
#include "zend_smart_str.h"

typedef struct {
	cpx_document *handle;
	/* Edits that no update has rendered. */
	bool is_pending;
	zend_object std;
} document_object;

static zend_object_handlers handlers;

static document_object *from_object(zend_object *object)
{
	return (document_object *) ((char *) object - offsetof(document_object, std));
}

static zend_object *create(zend_class_entry *class)
{
	document_object *object = zend_object_alloc(sizeof(document_object), class);
	object->handle = NULL;
	object->is_pending = false;
	zend_object_std_init(&object->std, class);
	object_properties_init(&object->std, class);
	object->std.handlers = &handlers;
	return &object->std;
}

/* PHP also calls this at the end of a request that failed. */
static void destroy(zend_object *object)
{
	cpx_document_free(from_object(object)->handle);
	zend_object_std_dtor(object);
}

/* Returns the document, or throws and returns null. */
static document_object *opened(zval *object)
{
	document_object *document = from_object(Z_OBJ_P(object));
	if (UNEXPECTED(document->handle == NULL)) {
		zend_throw_error(NULL, "The Citeprocx\\Document object is not initialized");
		return NULL;
	}
	return document;
}

static document_object *current(zval *object)
{
	document_object *document = opened(object);
	if (document != NULL && document->is_pending) {
		zend_throw_exception(spl_ce_LogicException,
			"the document has edits, call update() to render them", 0);
		return NULL;
	}
	return document;
}

/* For the end of every edit. Without success, nothing has changed. */
static void finish_edit(document_object *document, cpx_status status, cpx_error *error)
{
	if (citeprocx_ok(status, &error)) {
		document->is_pending = true;
	}
}

static bool check_index(const document_object *document, zend_long index, zend_long extra)
{
	zend_long count = (zend_long) cpx_document_citation_count(document->handle);
	if (index < 0 || index >= count + extra) {
		zend_throw_exception_ex(spl_ce_OutOfBoundsException, 0,
			"there is no citation " ZEND_LONG_FMT ", only " ZEND_LONG_FMT, index, count);
		return false;
	}
	return true;
}

/* The style and what a document needs with it. */
typedef struct {
	zval *style;
	HashTable *locales;
	char *lang;
	size_t lang_length;
	/* The number of the argument with the locales, for messages. */
	uint32_t argument;
} settings;

static bool is_wanted(const cpx_texts *wanted, const cpx_locale *locale)
{
	size_t length = 0;
	const char *lang = cpx_locale_lang(locale, &length);
	size_t count = cpx_texts_count(wanted);
	const size_t *ends = cpx_texts_offsets(wanted);
	const char *data = cpx_texts_data(wanted, NULL);
	for (size_t i = 0; lang != NULL && i < count; i++) {
		if (ends[i + 1] - ends[i] == length && memcmp(data + ends[i], lang, length) == 0) {
			return true;
		}
	}
	return false;
}

/* Without a locale, words such as "and" would silently be missing. */
static void throw_missing(const cpx_texts *wanted)
{
	size_t count = cpx_texts_count(wanted);
	const size_t *ends = cpx_texts_offsets(wanted);
	const char *data = cpx_texts_data(wanted, NULL);
	smart_str message = {0};
	smart_str_appends(&message, "none of the locales ");
	for (size_t i = 0; i < count; i++) {
		if (i > 0) {
			smart_str_appends(&message, ", ");
		}
		smart_str_appendl(&message, data + ends[i], ends[i + 1] - ends[i]);
	}
	smart_str_appends(&message, " was given; load their files, which are in the package "
		"citation-style-language/locales");
	smart_str_0(&message);
	zend_throw_exception(citeprocx_ce_invalid, ZSTR_VAL(message.s), 0);
	smart_str_free(&message);
}

/* Checks the locales and returns their handles, or throws and returns null. */
static const cpx_locale **read_locales(const settings *given)
{
	cpx_texts *wanted = NULL;
	cpx_error *error = NULL;
	cpx_status status = cpx_style_locales(
		citeprocx_style(given->style), given->lang, given->lang_length, &wanted, &error);
	if (!citeprocx_ok(status, &error)) {
		return NULL;
	}
	uint32_t held = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_TEXTS, wanted);
	const cpx_locale **handles =
		safe_emalloc(zend_hash_num_elements(given->locales) + 1, sizeof(*handles), 0);
	size_t count = 0;
	bool is_useful = false;
	zval *locale;
	ZEND_HASH_FOREACH_VAL(given->locales, locale) {
		ZVAL_DEREF(locale);
		if (Z_TYPE_P(locale) != IS_OBJECT || Z_OBJCE_P(locale) != citeprocx_ce_locale) {
			zend_argument_type_error(given->argument,
				"must only contain Citeprocx\\Locale objects, %s given",
				zend_zval_value_name(locale));
			break;
		}
		handles[count] = citeprocx_locale(locale);
		is_useful = is_useful || is_wanted(wanted, handles[count]);
		count++;
	} ZEND_HASH_FOREACH_END();
	if (!EG(exception) && !is_useful) {
		throw_missing(wanted);
	}
	citeprocx_drop(held);
	if (EG(exception)) {
		efree(handles);
		return NULL;
	}
	return handles;
}

/* Returns a new document, or throws and returns null. */
static cpx_document *new_document(
	const settings *given, zend_object *format, const citeprocx_limits *limits, bool links)
{
	const cpx_locale **locales = read_locales(given);
	if (locales == NULL) {
		return NULL;
	}
	uint32_t held = CITEPROCX_G(held_count);
	cpx_document *document = NULL;
	cpx_error *error = NULL;
	cpx_status status = cpx_document_new(citeprocx_style(given->style), given->lang,
		given->lang_length, locales, zend_hash_num_elements(given->locales),
		format != NULL ? citeprocx_format(format) : CPX_FORMAT_HTML,
		citeprocx_new_limits(limits), &document, &error);
	citeprocx_drop(held);
	efree(locales);
	if (status == CPX_OK && links) {
		/* This only fails if the document is null. */
		cpx_document_set_links(document, true, NULL);
	}
	return citeprocx_ok(status, &error) ? document : NULL;
}

ZEND_METHOD(Citeprocx_Document, __construct)
{
	settings given = {.argument = 2};
	zend_object *format = NULL;
	HashTable *limit_names = NULL;
	bool links = false;
	ZEND_PARSE_PARAMETERS_START(2, 6)
		Z_PARAM_OBJECT_OF_CLASS(given.style, citeprocx_ce_style)
		Z_PARAM_ARRAY_HT(given.locales)
		Z_PARAM_OPTIONAL
		Z_PARAM_STRING_OR_NULL(given.lang, given.lang_length)
		Z_PARAM_OBJ_OF_CLASS(format, citeprocx_ce_format)
		Z_PARAM_ARRAY_HT(limit_names)
		Z_PARAM_BOOL(links)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = from_object(Z_OBJ_P(ZEND_THIS));
	if (document->handle != NULL) {
		zend_throw_error(NULL, "The Citeprocx\\Document object is already initialized");
		return;
	}
	citeprocx_limits limits;
	if (citeprocx_read_limits(limit_names, 5, &limits)) {
		document->handle = new_document(&given, format, &limits, links);
	}
}

ZEND_METHOD(Citeprocx_Document, setStyle)
{
	settings given = {.argument = 2};
	ZEND_PARSE_PARAMETERS_START(2, 3)
		Z_PARAM_OBJECT_OF_CLASS(given.style, citeprocx_ce_style)
		Z_PARAM_ARRAY_HT(given.locales)
		Z_PARAM_OPTIONAL
		Z_PARAM_STRING_OR_NULL(given.lang, given.lang_length)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	const cpx_locale **locales = document != NULL ? read_locales(&given) : NULL;
	if (locales != NULL) {
		cpx_error *error = NULL;
		cpx_status status = cpx_document_set_style(document->handle,
			citeprocx_style(given.style), given.lang, given.lang_length, locales,
			zend_hash_num_elements(given.locales), &error);
		efree(locales);
		finish_edit(document, status, error);
	}
}

typedef cpx_status (*edit_with_text)(cpx_document *, const char *, size_t, cpx_error **);

/* For methods that take an array or its JSON. */
static void json_method(INTERNAL_FUNCTION_PARAMETERS, edit_with_text edit, bool only_objects)
{
	HashTable *array;
	zend_string *json;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ARRAY_HT_OR_STR(array, json)
	ZEND_PARSE_PARAMETERS_END();
	json = array != NULL ? citeprocx_json(array, only_objects) : zend_string_copy(json);
	if (json == NULL) {
		return;
	}
	/* Writing the JSON can have run code of the program. */
	document_object *document = opened(ZEND_THIS);
	if (document != NULL) {
		cpx_error *error = NULL;
		cpx_status status = edit(document->handle, ZSTR_VAL(json), ZSTR_LEN(json), &error);
		finish_edit(document, status, error);
	}
	zend_string_release(json);
}

ZEND_METHOD(Citeprocx_Document, addReferences)
{
	json_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_document_add_json, false);
}

ZEND_METHOD(Citeprocx_Document, setAbbreviations)
{
	json_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, cpx_document_set_abbreviations, true);
}

ZEND_METHOD(Citeprocx_Document, removeReference)
{
	zend_string *id;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_STR(id)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document != NULL) {
		cpx_error *error = NULL;
		cpx_status status = cpx_document_remove_reference(
			document->handle, ZSTR_VAL(id), ZSTR_LEN(id), &error);
		finish_edit(document, status, error);
	}
}

ZEND_METHOD(Citeprocx_Document, setUncited)
{
	HashTable *ids;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ARRAY_HT(ids)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document == NULL) {
		return;
	}
	size_t room = zend_hash_num_elements(ids), count = 0;
	const char **texts = safe_emalloc(room + 1, sizeof(*texts), 0);
	size_t *lengths = safe_emalloc(room + 1, sizeof(*lengths), 0);
	zval *id;
	ZEND_HASH_FOREACH_VAL(ids, id) {
		ZVAL_DEREF(id);
		if (Z_TYPE_P(id) != IS_STRING) {
			zend_argument_type_error(
				1, "must only contain strings, %s given", zend_zval_value_name(id));
			break;
		}
		texts[count] = Z_STRVAL_P(id);
		lengths[count++] = Z_STRLEN_P(id);
	} ZEND_HASH_FOREACH_END();
	if (!EG(exception)) {
		cpx_error *error = NULL;
		cpx_status status =
			cpx_document_set_uncited(document->handle, texts, lengths, count, &error);
		finish_edit(document, status, error);
	}
	efree(texts);
	efree(lengths);
}

ZEND_METHOD(Citeprocx_Document, setLanguages)
{
	zval *languages;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_OBJECT_OF_CLASS(languages, citeprocx_ce_languages)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document == NULL) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	cpx_languages *handle = citeprocx_new_languages(languages);
	if (handle != NULL) {
		cpx_error *error = NULL;
		cpx_status status = cpx_document_set_languages(document->handle, handle, &error);
		finish_edit(document, status, error);
	}
	citeprocx_drop(held);
}

typedef enum { AT_END, BEFORE, INSTEAD_OF } place;

/* The argument is the number of the citation, for messages. */
static void put_citation(zval *object, place place, zend_long index, zval *citable,
	const zend_long *note, uint32_t argument)
{
	document_object *document = opened(object);
	if (document == NULL
			|| (place != AT_END && !check_index(document, index, place == BEFORE))) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	cpx_citation *citation = citeprocx_new_citation(citable, note, argument);
	if (citation != NULL) {
		cpx_document *handle = document->handle;
		cpx_error *error = NULL;
		cpx_status status =
			place == AT_END ? cpx_document_push_citation(handle, citation, &error)
			: place == BEFORE
				? cpx_document_insert_citation(handle, (size_t) index, citation, &error)
				: cpx_document_replace_citation(handle, (size_t) index, citation, &error);
		finish_edit(document, status, error);
	}
	citeprocx_drop(held);
}

ZEND_METHOD(Citeprocx_Document, add)
{
	zval *citation;
	zend_long note = 0;
	bool has_no_note = true;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_ZVAL(citation)
		Z_PARAM_OPTIONAL
		Z_PARAM_LONG_OR_NULL(note, has_no_note)
	ZEND_PARSE_PARAMETERS_END();
	put_citation(ZEND_THIS, AT_END, 0, citation, has_no_note ? NULL : &note, 1);
}

static void place_method(INTERNAL_FUNCTION_PARAMETERS, place place)
{
	zend_long index, note = 0;
	zval *citation;
	bool has_no_note = true;
	ZEND_PARSE_PARAMETERS_START(2, 3)
		Z_PARAM_LONG(index)
		Z_PARAM_ZVAL(citation)
		Z_PARAM_OPTIONAL
		Z_PARAM_LONG_OR_NULL(note, has_no_note)
	ZEND_PARSE_PARAMETERS_END();
	put_citation(ZEND_THIS, place, index, citation, has_no_note ? NULL : &note, 2);
}

ZEND_METHOD(Citeprocx_Document, insert)
{
	place_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, BEFORE);
}

ZEND_METHOD(Citeprocx_Document, replace)
{
	place_method(INTERNAL_FUNCTION_PARAM_PASSTHRU, INSTEAD_OF);
}

ZEND_METHOD(Citeprocx_Document, remove)
{
	zend_long index;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_LONG(index)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document != NULL && check_index(document, index, 0)) {
		cpx_error *error = NULL;
		cpx_status status =
			cpx_document_remove_citation(document->handle, (size_t) index, &error);
		finish_edit(document, status, error);
	}
}

ZEND_METHOD(Citeprocx_Document, move)
{
	zend_long from, to;
	ZEND_PARSE_PARAMETERS_START(2, 2)
		Z_PARAM_LONG(from)
		Z_PARAM_LONG(to)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document != NULL && check_index(document, from, 0) && check_index(document, to, 0)) {
		cpx_error *error = NULL;
		cpx_status status = cpx_document_move_citation(
			document->handle, (size_t) from, (size_t) to, &error);
		finish_edit(document, status, error);
	}
}

ZEND_METHOD(Citeprocx_Document, setNote)
{
	zend_long index, note;
	ZEND_PARSE_PARAMETERS_START(2, 2)
		Z_PARAM_LONG(index)
		Z_PARAM_LONG(note)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = opened(ZEND_THIS);
	if (document != NULL && check_index(document, index, 0) && citeprocx_check_note(note, 2)) {
		cpx_error *error = NULL;
		cpx_status status = cpx_document_set_note(
			document->handle, (size_t) index, (uint32_t) note, &error);
		finish_edit(document, status, error);
	}
}

/* Makes an array of texts with their positions as keys. */
static void new_positions(
	zval *array, const size_t *positions, size_t count, const cpx_texts *texts)
{
	const size_t *ends = cpx_texts_offsets(texts);
	const char *data = cpx_texts_data(texts, NULL);
	array_init_size(array, (uint32_t) count);
	for (size_t i = 0; i < count && !CITEPROCX_MUST_STOP(); i++) {
		add_index_stringl(
			array, (zend_ulong) positions[i], data + ends[i], ends[i + 1] - ends[i]);
	}
}

ZEND_METHOD(Citeprocx_Document, update)
{
	ZEND_PARSE_PARAMETERS_NONE();
	document_object *document = opened(ZEND_THIS);
	if (document == NULL) {
		return;
	}
	cpx_changes *changes = NULL;
	cpx_error *error = NULL;
	if (!citeprocx_ok(cpx_document_update(document->handle, &changes, &error), &error)) {
		return;
	}
	document->is_pending = false;
	uint32_t held = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_CHANGES, changes);
	zval values[3];
	size_t count = 0;
	const size_t *positions = cpx_changes_citations(changes, &count);
	new_positions(&values[0], positions, count, cpx_changes_citation_texts(changes));
	positions = cpx_changes_entries(changes, &count);
	new_positions(&values[1], positions, count, cpx_changes_entry_texts(changes));
	ZVAL_BOOL(&values[2], cpx_changes_order(changes));
	citeprocx_new_value(return_value, citeprocx_ce_changes, 3, values);
	citeprocx_drop(held);
}

static void return_citation(zval *return_value, zval *object, zend_long index)
{
	const document_object *document = current(object);
	if (document != NULL && check_index(document, index, 0)) {
		size_t length = 0;
		const char *text = cpx_document_citation(document->handle, (size_t) index, &length);
		RETURN_STRINGL_FAST(text, length);
	}
}

ZEND_METHOD(Citeprocx_Document, citation)
{
	zend_long index;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_LONG(index)
	ZEND_PARSE_PARAMETERS_END();
	return_citation(return_value, ZEND_THIS, index);
}

static void new_citations(zval *list, zval *object)
{
	const document_object *document = current(object);
	cpx_texts *texts = NULL;
	cpx_error *error = NULL;
	if (document != NULL && citeprocx_ok(
			cpx_document_citations(document->handle, &texts, &error), &error)) {
		uint32_t held = CITEPROCX_G(held_count);
		citeprocx_list(citeprocx_hold(HELD_TEXTS, texts), list);
		citeprocx_drop(held);
	}
}

ZEND_METHOD(Citeprocx_Document, citations)
{
	ZEND_PARSE_PARAMETERS_NONE();
	new_citations(return_value, ZEND_THIS);
}

ZEND_METHOD(Citeprocx_Document, getIterator)
{
	ZEND_PARSE_PARAMETERS_NONE();
	zval list;
	ZVAL_UNDEF(&list);
	new_citations(&list, ZEND_THIS);
	if (!Z_ISUNDEF(list)) {
		object_init_ex(return_value, spl_ce_ArrayIterator);
		zend_call_known_instance_method_with_1_params(
			spl_ce_ArrayIterator->constructor, Z_OBJ_P(return_value), NULL, &list);
		zval_ptr_dtor(&list);
	}
}

/* Returns a list of objects that have a text from each of the three lists. */
static void return_objects(zval *return_value, zend_class_entry *class,
	const cpx_texts *const lists[3], const cpx_texts *errors)
{
	size_t count = cpx_texts_count(lists[0]);
	array_init_size(return_value, (uint32_t) count);
	for (size_t i = 0; i < count && !CITEPROCX_MUST_STOP(); i++) {
		zval object, values[3];
		zend_string *error = errors != NULL ? citeprocx_text(errors, i) : ZSTR_EMPTY_ALLOC();
		if (ZSTR_LEN(error) > 0) {
			citeprocx_new_limit_error(&object, error);
		} else {
			for (size_t j = 0; j < 3; j++) {
				ZVAL_STR(&values[j], citeprocx_text(lists[j], i));
			}
			citeprocx_new_value(&object, class, 3, values);
		}
		add_next_index_zval(return_value, &object);
	}
}

static void return_bibliography(zval *return_value, const cpx_document *document)
{
	cpx_texts *ids = NULL, *texts = NULL, *labels = NULL;
	cpx_error *error = NULL;
	if (!citeprocx_ok(cpx_document_bibliography(document, &ids, &texts, &error), &error)) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_TEXTS, ids);
	citeprocx_hold(HELD_TEXTS, texts);
	if (citeprocx_ok(cpx_document_labels(document, &labels, &error), &error)) {
		citeprocx_hold(HELD_TEXTS, labels);
		const cpx_texts *const lists[] = {ids, texts, labels};
		return_objects(return_value, citeprocx_ce_entry, lists, NULL);
	}
	citeprocx_drop(held);
}

ZEND_METHOD(Citeprocx_Document, bibliography)
{
	ZEND_PARSE_PARAMETERS_NONE();
	const document_object *document = current(ZEND_THIS);
	if (document != NULL) {
		return_bibliography(return_value, document->handle);
	}
}

ZEND_METHOD(Citeprocx_Document, render)
{
	zval *citable;
	zend_long note = 0;
	bool has_no_note = true;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_ZVAL(citable)
		Z_PARAM_OPTIONAL
		Z_PARAM_LONG_OR_NULL(note, has_no_note)
	ZEND_PARSE_PARAMETERS_END();
	document_object *document = current(ZEND_THIS);
	if (document == NULL) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	cpx_citation *citation = citeprocx_new_citation(citable, has_no_note ? NULL : &note, 1);
	if (citation != NULL) {
		cpx_texts *text = NULL;
		cpx_error *error = NULL;
		cpx_status status =
			cpx_document_render_citation(document->handle, citation, &text, &error);
		if (citeprocx_ok(status, &error)) {
			citeprocx_hold(HELD_TEXTS, text);
			const size_t *ends = cpx_texts_offsets(text);
			RETVAL_STRINGL(cpx_texts_data(text, NULL) + ends[0], ends[1] - ends[0]);
		}
	}
	citeprocx_drop(held);
}

ZEND_METHOD(Citeprocx_Document, renderEach)
{
	HashTable *array;
	zend_string *json;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ARRAY_HT_OR_STR(array, json)
	ZEND_PARSE_PARAMETERS_END();
	json = array != NULL ? citeprocx_json(array, false) : zend_string_copy(json);
	if (json == NULL) {
		return;
	}
	/* Writing the JSON can have run code of the program. */
	document_object *document = opened(ZEND_THIS);
	cpx_texts *citations = NULL, *entries = NULL, *labels = NULL, *errors = NULL;
	cpx_error *error = NULL;
	bool is_done = document != NULL && citeprocx_ok(
		cpx_document_render_each_json(document->handle, ZSTR_VAL(json), ZSTR_LEN(json),
			&citations, &entries, &labels, &errors, &error), &error);
	zend_string_release(json);
	if (is_done) {
		uint32_t held = CITEPROCX_G(held_count);
		citeprocx_hold(HELD_TEXTS, citations);
		citeprocx_hold(HELD_TEXTS, entries);
		citeprocx_hold(HELD_TEXTS, labels);
		citeprocx_hold(HELD_TEXTS, errors);
		const cpx_texts *const lists[] = {citations, entries, labels};
		return_objects(return_value, citeprocx_ce_rendered, lists, errors);
		citeprocx_drop(held);
	}
}

ZEND_METHOD(Citeprocx_Document, count)
{
	ZEND_PARSE_PARAMETERS_NONE();
	const document_object *document = opened(ZEND_THIS);
	if (document != NULL) {
		RETURN_LONG((zend_long) cpx_document_citation_count(document->handle));
	}
}

/* Reads the index of $document[$index]. */
static bool read_offset(zval *offset, zend_long *index)
{
	if (Z_TYPE_P(offset) != IS_LONG) {
		zend_type_error("Cannot access offset of type %s on Citeprocx\\Document",
			zend_zval_value_name(offset));
		return false;
	}
	*index = Z_LVAL_P(offset);
	return true;
}

ZEND_METHOD(Citeprocx_Document, offsetExists)
{
	zval *offset;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ZVAL(offset)
	ZEND_PARSE_PARAMETERS_END();
	const document_object *document = opened(ZEND_THIS);
	zend_long index;
	if (document != NULL && read_offset(offset, &index)) {
		RETURN_BOOL(index >= 0
			&& (zend_ulong) index < cpx_document_citation_count(document->handle));
	}
}

ZEND_METHOD(Citeprocx_Document, offsetGet)
{
	zval *offset;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ZVAL(offset)
	ZEND_PARSE_PARAMETERS_END();
	zend_long index;
	if (read_offset(offset, &index)) {
		return_citation(return_value, ZEND_THIS, index);
	}
}

ZEND_METHOD(Citeprocx_Document, offsetSet)
{
	zval *offset, *citation;
	ZEND_PARSE_PARAMETERS_START(2, 2)
		Z_PARAM_ZVAL(offset)
		Z_PARAM_ZVAL(citation)
	ZEND_PARSE_PARAMETERS_END();
	zend_long index = 0;
	if (Z_TYPE_P(offset) == IS_NULL) {
		put_citation(ZEND_THIS, AT_END, 0, citation, NULL, 2);
	} else if (read_offset(offset, &index)) {
		put_citation(ZEND_THIS, INSTEAD_OF, index, citation, NULL, 2);
	}
}

ZEND_METHOD(Citeprocx_Document, offsetUnset)
{
	zval *offset;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_ZVAL(offset)
	ZEND_PARSE_PARAMETERS_END();
	zend_throw_exception(spl_ce_LogicException,
		"unset() would leave a gap, call remove(), which changes the numbers behind it", 0);
}

/* Adds all references as uncited ones, so that they appear without citations. */
static bool add_all(cpx_document *document, const cpx_references *references)
{
	cpx_error *error = NULL;
	if (!citeprocx_ok(cpx_document_add_references(document, references, &error), &error)) {
		return false;
	}
	cpx_texts *ids = NULL;
	if (!citeprocx_ok(cpx_references_ids(references, &ids, &error), &error)) {
		return false;
	}
	uint32_t held = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_TEXTS, ids);
	size_t count = cpx_texts_count(ids);
	const size_t *ends = cpx_texts_offsets(ids);
	const char *data = cpx_texts_data(ids, NULL);
	const char **texts = safe_emalloc(count + 1, sizeof(*texts), 0);
	size_t *lengths = safe_emalloc(count + 1, sizeof(*lengths), 0);
	for (size_t i = 0; i < count; i++) {
		texts[i] = data + ends[i];
		lengths[i] = ends[i + 1] - ends[i];
	}
	cpx_status status = cpx_document_set_uncited(document, texts, lengths, count, &error);
	efree(texts);
	efree(lengths);
	citeprocx_drop(held);
	return citeprocx_ok(status, &error);
}

ZEND_FUNCTION(Citeprocx_render_bibliography)
{
	settings given = {.argument = 3};
	HashTable *array, *limit_names = NULL;
	zend_string *json;
	zend_object *format = NULL;
	bool links = false;
	ZEND_PARSE_PARAMETERS_START(3, 7)
		Z_PARAM_OBJECT_OF_CLASS(given.style, citeprocx_ce_style)
		Z_PARAM_ARRAY_HT_OR_STR(array, json)
		Z_PARAM_ARRAY_HT(given.locales)
		Z_PARAM_OPTIONAL
		Z_PARAM_STRING_OR_NULL(given.lang, given.lang_length)
		Z_PARAM_OBJ_OF_CLASS(format, citeprocx_ce_format)
		Z_PARAM_ARRAY_HT(limit_names)
		Z_PARAM_BOOL(links)
	ZEND_PARSE_PARAMETERS_END();
	citeprocx_limits limits;
	if (!citeprocx_read_limits(limit_names, 6, &limits)) {
		return;
	}
	json = array != NULL ? citeprocx_json(array, false) : zend_string_copy(json);
	if (json == NULL) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	cpx_references *references = NULL;
	cpx_error *error = NULL;
	cpx_status status = cpx_references_parse(
		ZSTR_VAL(json), ZSTR_LEN(json), citeprocx_new_limits(&limits), &references, &error);
	zend_string_release(json);
	citeprocx_drop(held);
	if (!citeprocx_ok(status, &error)) {
		return;
	}
	citeprocx_hold(HELD_REFERENCES, references);
	cpx_document *document = new_document(&given, format, &limits, links);
	if (document != NULL) {
		citeprocx_hold(HELD_DOCUMENT, document);
		cpx_changes *changes = NULL;
		if (add_all(document, references)
				&& citeprocx_ok(cpx_document_update(document, &changes, &error), &error)) {
			cpx_changes_free(changes);
			return_bibliography(return_value, document);
		}
	}
	citeprocx_drop(held);
}

void citeprocx_init_document(zend_class_entry *document)
{
	document->create_object = create;
	memcpy(&handlers, &std_object_handlers, sizeof(handlers));
	handlers.offset = offsetof(document_object, std);
	handlers.free_obj = destroy;
	handlers.clone_obj = NULL;
}
