/* Classes for plain data: citations, results, and languages. */

#include "php_citeprocx.h"

#include "zend_enum.h"
#include "zend_exceptions.h"

zend_class_entry *citeprocx_ce_format, *citeprocx_ce_authors, *citeprocx_ce_version,
	*citeprocx_ce_look, *citeprocx_ce_cite, *citeprocx_ce_citation, *citeprocx_ce_entry,
	*citeprocx_ce_rendered, *citeprocx_ce_changes, *citeprocx_ce_run, *citeprocx_ce_versions,
	*citeprocx_ce_languages;

/* Sets all properties in the order of the class and takes over the values. */
static void set_properties(zend_object *object, uint32_t count, zval *values)
{
	ZEND_ASSERT(object->ce->default_properties_count == (int) count);
	for (uint32_t i = 0; i < count; i++) {
		zval *property = OBJ_PROP_NUM(object, i);
		ZVAL_COPY_VALUE(property, &values[i]);
		/* It was marked as not initialized. */
		Z_PROP_FLAG_P(property) = 0;
	}
}

/* Makes an object without calling its constructor. */
void citeprocx_new_value(zval *object, zend_class_entry *class, uint32_t count, zval *values)
{
	object_init_ex(object, class);
	set_properties(Z_OBJ_P(object), count, values);
}

/* For constructors, which a program can call twice. */
static void construct(zval *object, uint32_t count, zval *values)
{
	if (Z_TYPE_P(OBJ_PROP_NUM(Z_OBJ_P(object), 0)) != IS_UNDEF) {
		zend_throw_error(
			NULL, "The %s object is already initialized", ZSTR_VAL(Z_OBJCE_P(object)->name));
		for (uint32_t i = 0; i < count; i++) {
			zval_ptr_dtor(&values[i]);
		}
		return;
	}
	set_properties(Z_OBJ_P(object), count, values);
}

static void string_or_null(zval *value, zend_string *string)
{
	if (string == NULL) {
		ZVAL_NULL(value);
	} else {
		ZVAL_STR_COPY(value, string);
	}
}

/* Copies a list of strings, or of cites too. Nobody can change it afterwards, which
 * references within the original would allow. */
static bool copy_list(zval *copy, HashTable *list, uint32_t argument, bool with_cites)
{
	array_init_size(copy, zend_hash_num_elements(list));
	zval *value;
	ZEND_HASH_FOREACH_VAL(list, value) {
		ZVAL_DEREF(value);
		bool is_cite = with_cites && Z_TYPE_P(value) == IS_OBJECT
			&& Z_OBJCE_P(value) == citeprocx_ce_cite;
		if (Z_TYPE_P(value) != IS_STRING && !is_cite) {
			zend_argument_type_error(argument, "must only contain %s, %s given",
				with_cites ? "strings and Citeprocx\\Cite objects" : "strings",
				zend_zval_value_name(value));
			zval_ptr_dtor(copy);
			ZVAL_UNDEF(copy);
			return false;
		}
		Z_TRY_ADDREF_P(value);
		add_next_index_zval(copy, value);
	} ZEND_HASH_FOREACH_END();
	return true;
}

/* Copies the case of an enumeration, or the one with this name if there is none. */
static void copy_case(zval *copy, zval *value, zend_class_entry *ce, const char *otherwise)
{
	if (value != NULL) {
		ZVAL_COPY(copy, value);
	} else {
		ZVAL_OBJ_COPY(copy, zend_enum_get_case_cstr(ce, otherwise));
	}
}

ZEND_METHOD(Citeprocx_Cite, __construct)
{
	zend_string *id, *locator = NULL, *label = NULL, *prefix = NULL, *suffix = NULL;
	zval *authors = NULL;
	ZEND_PARSE_PARAMETERS_START(1, 6)
		Z_PARAM_STR(id)
		Z_PARAM_OPTIONAL
		Z_PARAM_STR_OR_NULL(locator)
		Z_PARAM_STR_OR_NULL(label)
		Z_PARAM_STR_OR_NULL(prefix)
		Z_PARAM_STR_OR_NULL(suffix)
		Z_PARAM_OBJECT_OF_CLASS(authors, citeprocx_ce_authors)
	ZEND_PARSE_PARAMETERS_END();
	zval values[6];
	ZVAL_STR_COPY(&values[0], id);
	string_or_null(&values[1], locator);
	string_or_null(&values[2], label);
	string_or_null(&values[3], prefix);
	string_or_null(&values[4], suffix);
	copy_case(&values[5], authors, citeprocx_ce_authors, "Shown");
	construct(ZEND_THIS, 6, values);
}

bool citeprocx_check_note(zend_long note, uint32_t argument)
{
	if (note < 0 || (zend_ulong) note > UINT32_MAX) {
		zend_argument_value_error(argument, "must be the number of a note");
		return false;
	}
	return true;
}

ZEND_METHOD(Citeprocx_Citation, __construct)
{
	HashTable *cites;
	zend_long note = 0;
	ZEND_PARSE_PARAMETERS_START(1, 2)
		Z_PARAM_ARRAY_HT(cites)
		Z_PARAM_OPTIONAL
		Z_PARAM_LONG(note)
	ZEND_PARSE_PARAMETERS_END();
	zval values[2];
	if (!citeprocx_check_note(note, 2) || !copy_list(&values[0], cites, 1, true)) {
		return;
	}
	ZVAL_LONG(&values[1], note);
	construct(ZEND_THIS, 2, values);
}

ZEND_METHOD(Citeprocx_Entry, __construct)
{
	zend_string *id, *text, *label = ZSTR_EMPTY_ALLOC();
	ZEND_PARSE_PARAMETERS_START(2, 3)
		Z_PARAM_STR(id)
		Z_PARAM_STR(text)
		Z_PARAM_OPTIONAL
		Z_PARAM_STR(label)
	ZEND_PARSE_PARAMETERS_END();
	zval values[3];
	ZVAL_STR_COPY(&values[0], id);
	ZVAL_STR_COPY(&values[1], text);
	ZVAL_STR_COPY(&values[2], label);
	construct(ZEND_THIS, 3, values);
}

ZEND_METHOD(Citeprocx_Rendered, __construct)
{
	zend_string *citation, *entry, *label;
	ZEND_PARSE_PARAMETERS_START(3, 3)
		Z_PARAM_STR(citation)
		Z_PARAM_STR(entry)
		Z_PARAM_STR(label)
	ZEND_PARSE_PARAMETERS_END();
	zval values[3];
	ZVAL_STR_COPY(&values[0], citation);
	ZVAL_STR_COPY(&values[1], entry);
	ZVAL_STR_COPY(&values[2], label);
	construct(ZEND_THIS, 3, values);
}

ZEND_METHOD(Citeprocx_Changes, __construct)
{
	zval *citations, *entries;
	bool order;
	ZEND_PARSE_PARAMETERS_START(3, 3)
		Z_PARAM_ARRAY(citations)
		Z_PARAM_ARRAY(entries)
		Z_PARAM_BOOL(order)
	ZEND_PARSE_PARAMETERS_END();
	zval values[3];
	ZVAL_COPY(&values[0], citations);
	ZVAL_COPY(&values[1], entries);
	ZVAL_BOOL(&values[2], order);
	construct(ZEND_THIS, 3, values);
}

ZEND_METHOD(Citeprocx_Run, __construct)
{
	zend_string *text, *link = ZSTR_EMPTY_ALLOC();
	zval *looks;
	ZEND_PARSE_PARAMETERS_START(2, 3)
		Z_PARAM_STR(text)
		Z_PARAM_ARRAY(looks)
		Z_PARAM_OPTIONAL
		Z_PARAM_STR(link)
	ZEND_PARSE_PARAMETERS_END();
	zval values[3];
	ZVAL_STR_COPY(&values[0], text);
	ZVAL_COPY(&values[1], looks);
	ZVAL_STR_COPY(&values[2], link);
	construct(ZEND_THIS, 3, values);
}

ZEND_METHOD(Citeprocx_Versions, __construct)
{
	zval *main = NULL;
	HashTable *around[3] = {NULL, NULL, NULL};
	ZEND_PARSE_PARAMETERS_START(0, 4)
		Z_PARAM_OPTIONAL
		Z_PARAM_OBJECT_OF_CLASS(main, citeprocx_ce_version)
		Z_PARAM_ARRAY_HT_OR_NULL(around[0])
		Z_PARAM_ARRAY_HT_OR_NULL(around[1])
		Z_PARAM_ARRAY_HT_OR_NULL(around[2])
	ZEND_PARSE_PARAMETERS_END();
	zval values[4];
	copy_case(&values[0], main, citeprocx_ce_version, "Original");
	for (uint32_t i = 0; i < 3; i++) {
		ZVAL_NULL(&values[i + 1]);
		if (around[i] == NULL) {
			continue;
		}
		bool is_copied = copy_list(&values[i + 1], around[i], i + 2, false);
		if (is_copied && zend_hash_num_elements(around[i]) == 2) {
			continue;
		}
		if (is_copied) {
			zend_argument_value_error(i + 2, "must contain the text in front and the one behind");
		}
		for (uint32_t j = 0; j <= i + is_copied; j++) {
			zval_ptr_dtor(&values[j]);
		}
		return;
	}
	construct(ZEND_THIS, 4, values);
}

ZEND_METHOD(Citeprocx_Languages, __construct)
{
	HashTable *tags[3] = {NULL, NULL, NULL};
	zval *versions[6] = {NULL, NULL, NULL, NULL, NULL, NULL};
	ZEND_PARSE_PARAMETERS_START(0, 9)
		Z_PARAM_OPTIONAL
		Z_PARAM_ARRAY_HT(tags[0])
		Z_PARAM_ARRAY_HT(tags[1])
		Z_PARAM_ARRAY_HT(tags[2])
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[0], citeprocx_ce_versions)
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[1], citeprocx_ce_versions)
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[2], citeprocx_ce_versions)
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[3], citeprocx_ce_versions)
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[4], citeprocx_ce_versions)
		Z_PARAM_OBJECT_OF_CLASS_OR_NULL(versions[5], citeprocx_ce_versions)
	ZEND_PARSE_PARAMETERS_END();
	zval values[9];
	for (uint32_t i = 0; i < 3; i++) {
		if (tags[i] == NULL) {
			ZVAL_EMPTY_ARRAY(&values[i]);
		} else if (!copy_list(&values[i], tags[i], i + 1, false)) {
			while (i-- > 0) {
				zval_ptr_dtor(&values[i]);
			}
			return;
		}
	}
	for (uint32_t i = 0; i < 6; i++) {
		if (versions[i] == NULL) {
			ZVAL_NULL(&values[i + 3]);
		} else {
			ZVAL_COPY(&values[i + 3], versions[i]);
		}
	}
	construct(ZEND_THIS, 9, values);
}

/* Returns the position of a case, which is the number in the C interface. */
static int32_t case_number(zend_object *value)
{
	zend_string *name = Z_STR_P(zend_enum_fetch_case_name(value));
	zend_string *key;
	zend_class_constant *constant;
	int32_t number = 0;
	ZEND_HASH_FOREACH_STR_KEY_PTR(CE_CONSTANTS_TABLE(value->ce), key, constant) {
		if (zend_string_equals(key, name)) {
			break;
		}
		if (ZEND_CLASS_CONST_FLAGS(constant) & ZEND_CLASS_CONST_IS_CASE) {
			number++;
		}
	} ZEND_HASH_FOREACH_END();
	return number;
}

int32_t citeprocx_format(zend_object *format)
{
	return case_number(format);
}

static bool add_cite(cpx_citation *citation, zval *cite)
{
	cpx_error *error = NULL;
	if (Z_TYPE_P(cite) == IS_STRING) {
		return citeprocx_ok(
			cpx_citation_add(citation, Z_STRVAL_P(cite), Z_STRLEN_P(cite), &error), &error);
	}
	zval *id = OBJ_PROP_NUM(Z_OBJ_P(cite), 0);
	if (Z_TYPE_P(id) != IS_STRING) {
		zend_throw_error(NULL, "The Citeprocx\\Cite object is not initialized");
		return false;
	}
	if (!citeprocx_ok(
			cpx_citation_add(citation, Z_STRVAL_P(id), Z_STRLEN_P(id), &error), &error)) {
		return false;
	}
	/* The other properties have the order of CPX_CITE_... */
	for (int32_t part = 0; part < 4; part++) {
		zval *value = OBJ_PROP_NUM(Z_OBJ_P(cite), part + 1);
		if (Z_TYPE_P(value) == IS_STRING && !citeprocx_ok(cpx_citation_set(citation, part,
				Z_STRVAL_P(value), Z_STRLEN_P(value), &error), &error)) {
			return false;
		}
	}
	zval *authors = OBJ_PROP_NUM(Z_OBJ_P(cite), 5);
	return Z_TYPE_P(authors) != IS_OBJECT
		|| citeprocx_ok(
			cpx_citation_set_authors(citation, case_number(Z_OBJ_P(authors)), &error), &error);
}

/* Makes a handle and holds it, or throws and returns null. */
cpx_citation *citeprocx_new_citation(zval *citable, const zend_long *note, uint32_t argument)
{
	zend_long number = note != NULL ? *note : 0;
	bool is_object = Z_TYPE_P(citable) == IS_OBJECT;
	if (is_object && Z_OBJCE_P(citable) == citeprocx_ce_citation) {
		zend_object *citation = Z_OBJ_P(citable);
		citable = OBJ_PROP_NUM(citation, 0);
		if (Z_TYPE_P(citable) != IS_ARRAY) {
			zend_throw_error(NULL, "The Citeprocx\\Citation object is not initialized");
			return NULL;
		}
		if (note == NULL) {
			number = Z_LVAL_P(OBJ_PROP_NUM(citation, 1));
		}
	} else if (Z_TYPE_P(citable) != IS_STRING && Z_TYPE_P(citable) != IS_ARRAY
			&& !(is_object && Z_OBJCE_P(citable) == citeprocx_ce_cite)) {
		zend_argument_type_error(argument,
			"must be of type Citeprocx\\Citation|Citeprocx\\Cite|array|string, %s given",
			zend_zval_value_name(citable));
		return NULL;
	}
	if (!citeprocx_check_note(number, argument + 1)) {
		return NULL;
	}
	cpx_citation *handle = citeprocx_hold(HELD_CITATION, cpx_citation_new((uint32_t) number));
	if (Z_TYPE_P(citable) != IS_ARRAY) {
		return add_cite(handle, citable) ? handle : NULL;
	}
	zval *cite;
	ZEND_HASH_FOREACH_VAL(Z_ARRVAL_P(citable), cite) {
		ZVAL_DEREF(cite);
		if (Z_TYPE_P(cite) != IS_STRING
				&& (Z_TYPE_P(cite) != IS_OBJECT || Z_OBJCE_P(cite) != citeprocx_ce_cite)) {
			zend_argument_type_error(argument,
				"must only contain strings and Citeprocx\\Cite objects, %s given",
				zend_zval_value_name(cite));
			return NULL;
		}
		if (!add_cite(handle, cite)) {
			return NULL;
		}
	} ZEND_HASH_FOREACH_END();
	return handle;
}

static bool show_versions(cpx_languages *handle, int32_t fields, zend_object *versions)
{
	zval *main = OBJ_PROP_NUM(versions, 0);
	cpx_error *error = NULL;
	if (Z_TYPE_P(main) != IS_OBJECT) {
		zend_throw_error(NULL, "The Citeprocx\\Versions object is not initialized");
		return false;
	}
	cpx_status status =
		cpx_languages_set_main(handle, fields, case_number(Z_OBJ_P(main)), &error);
	if (!citeprocx_ok(status, &error)) {
		return false;
	}
	for (int32_t version = 0; version < 3; version++) {
		zval *around = OBJ_PROP_NUM(versions, version + 1);
		if (Z_TYPE_P(around) != IS_ARRAY) {
			continue;
		}
		zval *prefix = zend_hash_index_find(Z_ARRVAL_P(around), 0);
		zval *suffix = zend_hash_index_find(Z_ARRVAL_P(around), 1);
		status = cpx_languages_show(handle, fields, version, Z_STRVAL_P(prefix),
			Z_STRLEN_P(prefix), Z_STRVAL_P(suffix), Z_STRLEN_P(suffix), &error);
		if (!citeprocx_ok(status, &error)) {
			return false;
		}
	}
	return true;
}

/* Makes a handle and holds it, or throws and returns null. */
cpx_languages *citeprocx_new_languages(zval *languages)
{
	cpx_languages *handle = citeprocx_hold(HELD_LANGUAGES, cpx_languages_new());
	for (int32_t i = 0; i < 3; i++) {
		zval *tags = OBJ_PROP_NUM(Z_OBJ_P(languages), i), *tag;
		if (Z_TYPE_P(tags) != IS_ARRAY) {
			zend_throw_error(NULL, "The Citeprocx\\Languages object is not initialized");
			return NULL;
		}
		ZEND_HASH_FOREACH_VAL(Z_ARRVAL_P(tags), tag) {
			cpx_error *error = NULL;
			cpx_status status = cpx_languages_add(
				handle, i + 1, Z_STRVAL_P(tag), Z_STRLEN_P(tag), &error);
			if (!citeprocx_ok(status, &error)) {
				return NULL;
			}
		} ZEND_HASH_FOREACH_END();
	}
	for (int32_t fields = 0; fields < 6; fields++) {
		zval *versions = OBJ_PROP_NUM(Z_OBJ_P(languages), fields + 3);
		if (Z_TYPE_P(versions) == IS_OBJECT
				&& !show_versions(handle, fields, Z_OBJ_P(versions))) {
			return NULL;
		}
	}
	return handle;
}

ZEND_FUNCTION(Citeprocx_parse_runs)
{
	zend_string *text;
	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_STR(text)
	ZEND_PARSE_PARAMETERS_END();
	cpx_runs *runs = NULL;
	cpx_error *error = NULL;
	if (!citeprocx_ok(cpx_runs_parse(ZSTR_VAL(text), ZSTR_LEN(text), &runs, &error), &error)) {
		return;
	}
	uint32_t held = CITEPROCX_G(held_count);
	citeprocx_hold(HELD_RUNS, runs);

	static const char *const names[] = {"Italic", "Oblique", "Bold", "Light", "SmallCaps",
		"Underline", "Superscript", "Subscript", "StartsPart", "Paragraph", "LeftMargin",
		"RightInline", "Indent"};
	const cpx_texts *texts = cpx_runs_texts(runs), *links = cpx_runs_links(runs);
	size_t count = cpx_texts_count(texts);
	const uint32_t *looks = cpx_runs_looks(runs);
	array_init_size(return_value, (uint32_t) count);
	for (size_t i = 0; i < count && !CITEPROCX_MUST_STOP(); i++) {
		zval run, values[3];
		ZVAL_STR(&values[0], citeprocx_text(texts, i));
		array_init(&values[1]);
		for (size_t bit = 0; bit < sizeof(names) / sizeof(names[0]); bit++) {
			if (looks[i] >> bit & 1) {
				zval look;
				ZVAL_OBJ_COPY(&look, zend_enum_get_case_cstr(citeprocx_ce_look, names[bit]));
				add_next_index_zval(&values[1], &look);
			}
		}
		ZVAL_STR(&values[2], citeprocx_text(links, i));
		citeprocx_new_value(&run, citeprocx_ce_run, 3, values);
		add_next_index_zval(return_value, &run);
	}
	citeprocx_drop(held);
}
