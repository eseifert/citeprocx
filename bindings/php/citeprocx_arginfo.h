/* This is a generated file, edit citeprocx.stub.php instead.
 * Stub hash: 9aa492fc94b02fbf8d57dd0b89c7582c9deee8e4 */

#include "zend_enum.h"

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_Citeprocx_render_bibliography, 0, 3, IS_ARRAY, 0)
	ZEND_ARG_OBJ_INFO(0, style, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_MASK(0, references, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
	ZEND_ARG_TYPE_INFO(0, locales, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, lang, IS_STRING, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, format, Citeprocx\\Format, 0, "Citeprocx\\Format::Html")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, links, _IS_BOOL, 0, "false")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_Citeprocx_parse_runs, 0, 1, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO(0, text, IS_STRING, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Locale___construct, 0, 0, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Locale_fromFile, 0, 1, Citeprocx\\Locale, 0)
	ZEND_ARG_TYPE_INFO(0, path, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Locale_parse, 0, 1, Citeprocx\\Locale, 0)
	ZEND_ARG_TYPE_INFO(0, xml, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Locale_lang, 0, 0, IS_STRING, 1)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Style___construct arginfo_class_Citeprocx_Locale___construct

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Style_fromFile, 0, 1, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_INFO(0, path, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Style_parse, 0, 1, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_INFO(0, xml, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_id, 0, 0, IS_STRING, 0)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Style_title arginfo_class_Citeprocx_Style_id

#define arginfo_class_Citeprocx_Style_parent arginfo_class_Citeprocx_Locale_lang

#define arginfo_class_Citeprocx_Style_defaultLocale arginfo_class_Citeprocx_Locale_lang

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_usesNotes, 0, 0, _IS_BOOL, 0)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Style_hasBibliography arginfo_class_Citeprocx_Style_usesNotes

#define arginfo_class_Citeprocx_Style_hangingIndent arginfo_class_Citeprocx_Style_usesNotes

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_entrySpacing, 0, 0, IS_LONG, 0)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Style_lineSpacing arginfo_class_Citeprocx_Style_entrySpacing

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Style_secondFieldAlign, 0, 0, Citeprocx\\SecondFieldAlign, 1)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_warnings, 0, 0, IS_ARRAY, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_locales, 0, 0, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, lang, IS_STRING, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Style_modules, 0, 1, IS_ARRAY, 0)
	ZEND_ARG_TYPE_MASK(0, references, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, lang, IS_STRING, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Style_withModules, 0, 1, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_INFO(0, modules, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Cite___construct, 0, 0, 1)
	ZEND_ARG_TYPE_INFO(0, id, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, locator, IS_STRING, 1, "null")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, label, IS_STRING, 1, "null")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, prefix, IS_STRING, 1, "null")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, suffix, IS_STRING, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, authors, Citeprocx\\Authors, 0, "Citeprocx\\Authors::Shown")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Citation___construct, 0, 0, 1)
	ZEND_ARG_TYPE_INFO(0, cites, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, note, IS_LONG, 0, "0")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Entry___construct, 0, 0, 2)
	ZEND_ARG_TYPE_INFO(0, id, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, text, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, label, IS_STRING, 0, "\"\"")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Rendered___construct, 0, 0, 3)
	ZEND_ARG_TYPE_INFO(0, citation, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, entry, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, label, IS_STRING, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Changes___construct, 0, 0, 3)
	ZEND_ARG_TYPE_INFO(0, citations, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO(0, entries, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO(0, order, _IS_BOOL, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Run___construct, 0, 0, 2)
	ZEND_ARG_TYPE_INFO(0, text, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, looks, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, link, IS_STRING, 0, "\"\"")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Versions___construct, 0, 0, 0)
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, main, Citeprocx\\Version, 0, "Citeprocx\\Version::Original")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, original, IS_ARRAY, 1, "null")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, transliteration, IS_ARRAY, 1, "null")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, translation, IS_ARRAY, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Languages___construct, 0, 0, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, transliterations, IS_ARRAY, 0, "[]")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, translations, IS_ARRAY, 0, "[]")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, sorting, IS_ARRAY, 0, "[]")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, persons, Citeprocx\\Versions, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, institutions, Citeprocx\\Versions, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, titles, Citeprocx\\Versions, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, journals, Citeprocx\\Versions, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, publishers, Citeprocx\\Versions, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, places, Citeprocx\\Versions, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_INFO_EX(arginfo_class_Citeprocx_Document___construct, 0, 0, 2)
	ZEND_ARG_OBJ_INFO(0, style, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_INFO(0, locales, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, lang, IS_STRING, 1, "null")
	ZEND_ARG_OBJ_INFO_WITH_DEFAULT_VALUE(0, format, Citeprocx\\Format, 0, "Citeprocx\\Format::Html")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, limits, IS_ARRAY, 0, "[]")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, links, _IS_BOOL, 0, "false")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_setStyle, 0, 2, IS_VOID, 0)
	ZEND_ARG_OBJ_INFO(0, style, Citeprocx\\Style, 0)
	ZEND_ARG_TYPE_INFO(0, locales, IS_ARRAY, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, lang, IS_STRING, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_addReferences, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_MASK(0, references, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_removeReference, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, id, IS_STRING, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_setUncited, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, ids, IS_ARRAY, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_setAbbreviations, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_MASK(0, lists, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_setLanguages, 0, 1, IS_VOID, 0)
	ZEND_ARG_OBJ_INFO(0, languages, Citeprocx\\Languages, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_add, 0, 1, IS_VOID, 0)
	ZEND_ARG_OBJ_TYPE_MASK(0, citation, Citeprocx\\Citation|Citeprocx\\Cite, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, note, IS_LONG, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_insert, 0, 2, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, index, IS_LONG, 0)
	ZEND_ARG_OBJ_TYPE_MASK(0, citation, Citeprocx\\Citation|Citeprocx\\Cite, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, note, IS_LONG, 1, "null")
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Document_replace arginfo_class_Citeprocx_Document_insert

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_remove, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, index, IS_LONG, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_move, 0, 2, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, from, IS_LONG, 0)
	ZEND_ARG_TYPE_INFO(0, to, IS_LONG, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_setNote, 0, 2, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, index, IS_LONG, 0)
	ZEND_ARG_TYPE_INFO(0, note, IS_LONG, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Document_update, 0, 0, Citeprocx\\Changes, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_citation, 0, 1, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, index, IS_LONG, 0)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Document_citations arginfo_class_Citeprocx_Style_warnings

#define arginfo_class_Citeprocx_Document_bibliography arginfo_class_Citeprocx_Style_warnings

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_render, 0, 1, IS_STRING, 0)
	ZEND_ARG_OBJ_TYPE_MASK(0, citation, Citeprocx\\Citation|Citeprocx\\Cite, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, note, IS_LONG, 1, "null")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_renderEach, 0, 1, IS_ARRAY, 0)
	ZEND_ARG_TYPE_MASK(0, references, MAY_BE_ARRAY|MAY_BE_STRING, NULL)
ZEND_END_ARG_INFO()

#define arginfo_class_Citeprocx_Document_count arginfo_class_Citeprocx_Style_entrySpacing

ZEND_BEGIN_ARG_WITH_RETURN_OBJ_INFO_EX(arginfo_class_Citeprocx_Document_getIterator, 0, 0, Iterator, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_offsetExists, 0, 1, _IS_BOOL, 0)
	ZEND_ARG_TYPE_INFO(0, offset, IS_MIXED, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_offsetGet, 0, 1, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, offset, IS_MIXED, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_offsetSet, 0, 2, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, offset, IS_MIXED, 0)
	ZEND_ARG_TYPE_INFO(0, value, IS_MIXED, 0)
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_class_Citeprocx_Document_offsetUnset, 0, 1, IS_VOID, 0)
	ZEND_ARG_TYPE_INFO(0, offset, IS_MIXED, 0)
ZEND_END_ARG_INFO()

ZEND_FUNCTION(Citeprocx_render_bibliography);
ZEND_FUNCTION(Citeprocx_parse_runs);
ZEND_METHOD(Citeprocx_Locale, __construct);
ZEND_METHOD(Citeprocx_Locale, fromFile);
ZEND_METHOD(Citeprocx_Locale, parse);
ZEND_METHOD(Citeprocx_Locale, lang);
ZEND_METHOD(Citeprocx_Style, __construct);
ZEND_METHOD(Citeprocx_Style, fromFile);
ZEND_METHOD(Citeprocx_Style, parse);
ZEND_METHOD(Citeprocx_Style, id);
ZEND_METHOD(Citeprocx_Style, title);
ZEND_METHOD(Citeprocx_Style, parent);
ZEND_METHOD(Citeprocx_Style, defaultLocale);
ZEND_METHOD(Citeprocx_Style, usesNotes);
ZEND_METHOD(Citeprocx_Style, hasBibliography);
ZEND_METHOD(Citeprocx_Style, hangingIndent);
ZEND_METHOD(Citeprocx_Style, entrySpacing);
ZEND_METHOD(Citeprocx_Style, lineSpacing);
ZEND_METHOD(Citeprocx_Style, secondFieldAlign);
ZEND_METHOD(Citeprocx_Style, warnings);
ZEND_METHOD(Citeprocx_Style, locales);
ZEND_METHOD(Citeprocx_Style, modules);
ZEND_METHOD(Citeprocx_Style, withModules);
ZEND_METHOD(Citeprocx_Cite, __construct);
ZEND_METHOD(Citeprocx_Citation, __construct);
ZEND_METHOD(Citeprocx_Entry, __construct);
ZEND_METHOD(Citeprocx_Rendered, __construct);
ZEND_METHOD(Citeprocx_Changes, __construct);
ZEND_METHOD(Citeprocx_Run, __construct);
ZEND_METHOD(Citeprocx_Versions, __construct);
ZEND_METHOD(Citeprocx_Languages, __construct);
ZEND_METHOD(Citeprocx_Document, __construct);
ZEND_METHOD(Citeprocx_Document, setStyle);
ZEND_METHOD(Citeprocx_Document, addReferences);
ZEND_METHOD(Citeprocx_Document, removeReference);
ZEND_METHOD(Citeprocx_Document, setUncited);
ZEND_METHOD(Citeprocx_Document, setAbbreviations);
ZEND_METHOD(Citeprocx_Document, setLanguages);
ZEND_METHOD(Citeprocx_Document, add);
ZEND_METHOD(Citeprocx_Document, insert);
ZEND_METHOD(Citeprocx_Document, replace);
ZEND_METHOD(Citeprocx_Document, remove);
ZEND_METHOD(Citeprocx_Document, move);
ZEND_METHOD(Citeprocx_Document, setNote);
ZEND_METHOD(Citeprocx_Document, update);
ZEND_METHOD(Citeprocx_Document, citation);
ZEND_METHOD(Citeprocx_Document, citations);
ZEND_METHOD(Citeprocx_Document, bibliography);
ZEND_METHOD(Citeprocx_Document, render);
ZEND_METHOD(Citeprocx_Document, renderEach);
ZEND_METHOD(Citeprocx_Document, count);
ZEND_METHOD(Citeprocx_Document, getIterator);
ZEND_METHOD(Citeprocx_Document, offsetExists);
ZEND_METHOD(Citeprocx_Document, offsetGet);
ZEND_METHOD(Citeprocx_Document, offsetSet);
ZEND_METHOD(Citeprocx_Document, offsetUnset);

static const zend_function_entry ext_functions[] = {
#if (PHP_VERSION_ID >= 80400)
	ZEND_RAW_FENTRY(ZEND_NS_NAME("Citeprocx", "render_bibliography"), zif_Citeprocx_render_bibliography, arginfo_Citeprocx_render_bibliography, 0, NULL, NULL)
#else
	ZEND_RAW_FENTRY(ZEND_NS_NAME("Citeprocx", "render_bibliography"), zif_Citeprocx_render_bibliography, arginfo_Citeprocx_render_bibliography, 0)
#endif
#if (PHP_VERSION_ID >= 80400)
	ZEND_RAW_FENTRY(ZEND_NS_NAME("Citeprocx", "parse_runs"), zif_Citeprocx_parse_runs, arginfo_Citeprocx_parse_runs, 0, NULL, NULL)
#else
	ZEND_RAW_FENTRY(ZEND_NS_NAME("Citeprocx", "parse_runs"), zif_Citeprocx_parse_runs, arginfo_Citeprocx_parse_runs, 0)
#endif
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Locale_methods[] = {
	ZEND_ME(Citeprocx_Locale, __construct, arginfo_class_Citeprocx_Locale___construct, ZEND_ACC_PRIVATE)
	ZEND_ME(Citeprocx_Locale, fromFile, arginfo_class_Citeprocx_Locale_fromFile, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC)
	ZEND_ME(Citeprocx_Locale, parse, arginfo_class_Citeprocx_Locale_parse, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC)
	ZEND_ME(Citeprocx_Locale, lang, arginfo_class_Citeprocx_Locale_lang, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Style_methods[] = {
	ZEND_ME(Citeprocx_Style, __construct, arginfo_class_Citeprocx_Style___construct, ZEND_ACC_PRIVATE)
	ZEND_ME(Citeprocx_Style, fromFile, arginfo_class_Citeprocx_Style_fromFile, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC)
	ZEND_ME(Citeprocx_Style, parse, arginfo_class_Citeprocx_Style_parse, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC)
	ZEND_ME(Citeprocx_Style, id, arginfo_class_Citeprocx_Style_id, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, title, arginfo_class_Citeprocx_Style_title, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, parent, arginfo_class_Citeprocx_Style_parent, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, defaultLocale, arginfo_class_Citeprocx_Style_defaultLocale, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, usesNotes, arginfo_class_Citeprocx_Style_usesNotes, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, hasBibliography, arginfo_class_Citeprocx_Style_hasBibliography, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, hangingIndent, arginfo_class_Citeprocx_Style_hangingIndent, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, entrySpacing, arginfo_class_Citeprocx_Style_entrySpacing, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, lineSpacing, arginfo_class_Citeprocx_Style_lineSpacing, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, secondFieldAlign, arginfo_class_Citeprocx_Style_secondFieldAlign, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, warnings, arginfo_class_Citeprocx_Style_warnings, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, locales, arginfo_class_Citeprocx_Style_locales, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, modules, arginfo_class_Citeprocx_Style_modules, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, withModules, arginfo_class_Citeprocx_Style_withModules, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Cite_methods[] = {
	ZEND_ME(Citeprocx_Cite, __construct, arginfo_class_Citeprocx_Cite___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Citation_methods[] = {
	ZEND_ME(Citeprocx_Citation, __construct, arginfo_class_Citeprocx_Citation___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Entry_methods[] = {
	ZEND_ME(Citeprocx_Entry, __construct, arginfo_class_Citeprocx_Entry___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Rendered_methods[] = {
	ZEND_ME(Citeprocx_Rendered, __construct, arginfo_class_Citeprocx_Rendered___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Changes_methods[] = {
	ZEND_ME(Citeprocx_Changes, __construct, arginfo_class_Citeprocx_Changes___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Run_methods[] = {
	ZEND_ME(Citeprocx_Run, __construct, arginfo_class_Citeprocx_Run___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Versions_methods[] = {
	ZEND_ME(Citeprocx_Versions, __construct, arginfo_class_Citeprocx_Versions___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Languages_methods[] = {
	ZEND_ME(Citeprocx_Languages, __construct, arginfo_class_Citeprocx_Languages___construct, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static const zend_function_entry class_Citeprocx_Document_methods[] = {
	ZEND_ME(Citeprocx_Document, __construct, arginfo_class_Citeprocx_Document___construct, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, setStyle, arginfo_class_Citeprocx_Document_setStyle, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, addReferences, arginfo_class_Citeprocx_Document_addReferences, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, removeReference, arginfo_class_Citeprocx_Document_removeReference, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, setUncited, arginfo_class_Citeprocx_Document_setUncited, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, setAbbreviations, arginfo_class_Citeprocx_Document_setAbbreviations, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, setLanguages, arginfo_class_Citeprocx_Document_setLanguages, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, add, arginfo_class_Citeprocx_Document_add, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, insert, arginfo_class_Citeprocx_Document_insert, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, replace, arginfo_class_Citeprocx_Document_replace, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, remove, arginfo_class_Citeprocx_Document_remove, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, move, arginfo_class_Citeprocx_Document_move, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, setNote, arginfo_class_Citeprocx_Document_setNote, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, update, arginfo_class_Citeprocx_Document_update, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, citation, arginfo_class_Citeprocx_Document_citation, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, citations, arginfo_class_Citeprocx_Document_citations, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, bibliography, arginfo_class_Citeprocx_Document_bibliography, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, render, arginfo_class_Citeprocx_Document_render, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, renderEach, arginfo_class_Citeprocx_Document_renderEach, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, count, arginfo_class_Citeprocx_Document_count, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, getIterator, arginfo_class_Citeprocx_Document_getIterator, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, offsetExists, arginfo_class_Citeprocx_Document_offsetExists, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, offsetGet, arginfo_class_Citeprocx_Document_offsetGet, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, offsetSet, arginfo_class_Citeprocx_Document_offsetSet, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Document, offsetUnset, arginfo_class_Citeprocx_Document_offsetUnset, ZEND_ACC_PUBLIC)
	ZEND_FE_END
};

static zend_class_entry *register_class_Citeprocx_Exception(zend_class_entry *class_entry_RuntimeException)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Exception", NULL);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, class_entry_RuntimeException, 0);
#else
	class_entry = zend_register_internal_class_ex(&ce, class_entry_RuntimeException);
#endif

	zval property_offset_default_value;
	ZVAL_UNDEF(&property_offset_default_value);
	zend_string *property_offset_name = zend_string_init("offset", sizeof("offset") - 1, true);
	zend_declare_typed_property(class_entry, property_offset_name, &property_offset_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_LONG|MAY_BE_NULL));
	zend_string_release_ex(property_offset_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_SyntaxException(zend_class_entry *class_entry_Citeprocx_Exception)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "SyntaxException", NULL);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, class_entry_Citeprocx_Exception, ZEND_ACC_FINAL);
#else
	class_entry = zend_register_internal_class_ex(&ce, class_entry_Citeprocx_Exception);
	class_entry->ce_flags |= ZEND_ACC_FINAL;
#endif

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_InvalidException(zend_class_entry *class_entry_Citeprocx_Exception)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "InvalidException", NULL);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, class_entry_Citeprocx_Exception, ZEND_ACC_FINAL);
#else
	class_entry = zend_register_internal_class_ex(&ce, class_entry_Citeprocx_Exception);
	class_entry->ce_flags |= ZEND_ACC_FINAL;
#endif

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_LimitException(zend_class_entry *class_entry_Citeprocx_Exception)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "LimitException", NULL);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, class_entry_Citeprocx_Exception, ZEND_ACC_FINAL);
#else
	class_entry = zend_register_internal_class_ex(&ce, class_entry_Citeprocx_Exception);
	class_entry->ce_flags |= ZEND_ACC_FINAL;
#endif

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Format(void)
{
	zend_class_entry *class_entry = zend_register_internal_enum("Citeprocx\\Format", IS_STRING, NULL);

	zval enum_case_Html_value;
	zend_string *enum_case_Html_value_str = zend_string_init("html", strlen("html"), 1);
	ZVAL_STR(&enum_case_Html_value, enum_case_Html_value_str);
	zend_enum_add_case_cstr(class_entry, "Html", &enum_case_Html_value);

	zval enum_case_Plain_value;
	zend_string *enum_case_Plain_value_str = zend_string_init("plain", strlen("plain"), 1);
	ZVAL_STR(&enum_case_Plain_value, enum_case_Plain_value_str);
	zend_enum_add_case_cstr(class_entry, "Plain", &enum_case_Plain_value);

	zval enum_case_Latex_value;
	zend_string *enum_case_Latex_value_str = zend_string_init("latex", strlen("latex"), 1);
	ZVAL_STR(&enum_case_Latex_value, enum_case_Latex_value_str);
	zend_enum_add_case_cstr(class_entry, "Latex", &enum_case_Latex_value);

	zval enum_case_Typst_value;
	zend_string *enum_case_Typst_value_str = zend_string_init("typst", strlen("typst"), 1);
	ZVAL_STR(&enum_case_Typst_value, enum_case_Typst_value_str);
	zend_enum_add_case_cstr(class_entry, "Typst", &enum_case_Typst_value);

	zval enum_case_Rtf_value;
	zend_string *enum_case_Rtf_value_str = zend_string_init("rtf", strlen("rtf"), 1);
	ZVAL_STR(&enum_case_Rtf_value, enum_case_Rtf_value_str);
	zend_enum_add_case_cstr(class_entry, "Rtf", &enum_case_Rtf_value);

	zval enum_case_Markdown_value;
	zend_string *enum_case_Markdown_value_str = zend_string_init("markdown", strlen("markdown"), 1);
	ZVAL_STR(&enum_case_Markdown_value, enum_case_Markdown_value_str);
	zend_enum_add_case_cstr(class_entry, "Markdown", &enum_case_Markdown_value);

	zval enum_case_RestructuredText_value;
	zend_string *enum_case_RestructuredText_value_str = zend_string_init("restructuredtext", strlen("restructuredtext"), 1);
	ZVAL_STR(&enum_case_RestructuredText_value, enum_case_RestructuredText_value_str);
	zend_enum_add_case_cstr(class_entry, "RestructuredText", &enum_case_RestructuredText_value);

	zval enum_case_Runs_value;
	zend_string *enum_case_Runs_value_str = zend_string_init("runs", strlen("runs"), 1);
	ZVAL_STR(&enum_case_Runs_value, enum_case_Runs_value_str);
	zend_enum_add_case_cstr(class_entry, "Runs", &enum_case_Runs_value);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_SecondFieldAlign(void)
{
	zend_class_entry *class_entry = zend_register_internal_enum("Citeprocx\\SecondFieldAlign", IS_STRING, NULL);

	zval enum_case_Flush_value;
	zend_string *enum_case_Flush_value_str = zend_string_init("flush", strlen("flush"), 1);
	ZVAL_STR(&enum_case_Flush_value, enum_case_Flush_value_str);
	zend_enum_add_case_cstr(class_entry, "Flush", &enum_case_Flush_value);

	zval enum_case_Margin_value;
	zend_string *enum_case_Margin_value_str = zend_string_init("margin", strlen("margin"), 1);
	ZVAL_STR(&enum_case_Margin_value, enum_case_Margin_value_str);
	zend_enum_add_case_cstr(class_entry, "Margin", &enum_case_Margin_value);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Authors(void)
{
	zend_class_entry *class_entry = zend_register_internal_enum("Citeprocx\\Authors", IS_STRING, NULL);

	zval enum_case_Shown_value;
	zend_string *enum_case_Shown_value_str = zend_string_init("shown", strlen("shown"), 1);
	ZVAL_STR(&enum_case_Shown_value, enum_case_Shown_value_str);
	zend_enum_add_case_cstr(class_entry, "Shown", &enum_case_Shown_value);

	zval enum_case_Hidden_value;
	zend_string *enum_case_Hidden_value_str = zend_string_init("hidden", strlen("hidden"), 1);
	ZVAL_STR(&enum_case_Hidden_value, enum_case_Hidden_value_str);
	zend_enum_add_case_cstr(class_entry, "Hidden", &enum_case_Hidden_value);

	zval enum_case_Only_value;
	zend_string *enum_case_Only_value_str = zend_string_init("only", strlen("only"), 1);
	ZVAL_STR(&enum_case_Only_value, enum_case_Only_value_str);
	zend_enum_add_case_cstr(class_entry, "Only", &enum_case_Only_value);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Version(void)
{
	zend_class_entry *class_entry = zend_register_internal_enum("Citeprocx\\Version", IS_STRING, NULL);

	zval enum_case_Original_value;
	zend_string *enum_case_Original_value_str = zend_string_init("original", strlen("original"), 1);
	ZVAL_STR(&enum_case_Original_value, enum_case_Original_value_str);
	zend_enum_add_case_cstr(class_entry, "Original", &enum_case_Original_value);

	zval enum_case_Transliteration_value;
	zend_string *enum_case_Transliteration_value_str = zend_string_init("transliteration", strlen("transliteration"), 1);
	ZVAL_STR(&enum_case_Transliteration_value, enum_case_Transliteration_value_str);
	zend_enum_add_case_cstr(class_entry, "Transliteration", &enum_case_Transliteration_value);

	zval enum_case_Translation_value;
	zend_string *enum_case_Translation_value_str = zend_string_init("translation", strlen("translation"), 1);
	ZVAL_STR(&enum_case_Translation_value, enum_case_Translation_value_str);
	zend_enum_add_case_cstr(class_entry, "Translation", &enum_case_Translation_value);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Look(void)
{
	zend_class_entry *class_entry = zend_register_internal_enum("Citeprocx\\Look", IS_STRING, NULL);

	zval enum_case_Italic_value;
	zend_string *enum_case_Italic_value_str = zend_string_init("italic", strlen("italic"), 1);
	ZVAL_STR(&enum_case_Italic_value, enum_case_Italic_value_str);
	zend_enum_add_case_cstr(class_entry, "Italic", &enum_case_Italic_value);

	zval enum_case_Oblique_value;
	zend_string *enum_case_Oblique_value_str = zend_string_init("oblique", strlen("oblique"), 1);
	ZVAL_STR(&enum_case_Oblique_value, enum_case_Oblique_value_str);
	zend_enum_add_case_cstr(class_entry, "Oblique", &enum_case_Oblique_value);

	zval enum_case_Bold_value;
	zend_string *enum_case_Bold_value_str = zend_string_init("bold", strlen("bold"), 1);
	ZVAL_STR(&enum_case_Bold_value, enum_case_Bold_value_str);
	zend_enum_add_case_cstr(class_entry, "Bold", &enum_case_Bold_value);

	zval enum_case_Light_value;
	zend_string *enum_case_Light_value_str = zend_string_init("light", strlen("light"), 1);
	ZVAL_STR(&enum_case_Light_value, enum_case_Light_value_str);
	zend_enum_add_case_cstr(class_entry, "Light", &enum_case_Light_value);

	zval enum_case_SmallCaps_value;
	zend_string *enum_case_SmallCaps_value_str = zend_string_init("small_caps", strlen("small_caps"), 1);
	ZVAL_STR(&enum_case_SmallCaps_value, enum_case_SmallCaps_value_str);
	zend_enum_add_case_cstr(class_entry, "SmallCaps", &enum_case_SmallCaps_value);

	zval enum_case_Underline_value;
	zend_string *enum_case_Underline_value_str = zend_string_init("underline", strlen("underline"), 1);
	ZVAL_STR(&enum_case_Underline_value, enum_case_Underline_value_str);
	zend_enum_add_case_cstr(class_entry, "Underline", &enum_case_Underline_value);

	zval enum_case_Superscript_value;
	zend_string *enum_case_Superscript_value_str = zend_string_init("superscript", strlen("superscript"), 1);
	ZVAL_STR(&enum_case_Superscript_value, enum_case_Superscript_value_str);
	zend_enum_add_case_cstr(class_entry, "Superscript", &enum_case_Superscript_value);

	zval enum_case_Subscript_value;
	zend_string *enum_case_Subscript_value_str = zend_string_init("subscript", strlen("subscript"), 1);
	ZVAL_STR(&enum_case_Subscript_value, enum_case_Subscript_value_str);
	zend_enum_add_case_cstr(class_entry, "Subscript", &enum_case_Subscript_value);

	zval enum_case_StartsPart_value;
	zend_string *enum_case_StartsPart_value_str = zend_string_init("starts_part", strlen("starts_part"), 1);
	ZVAL_STR(&enum_case_StartsPart_value, enum_case_StartsPart_value_str);
	zend_enum_add_case_cstr(class_entry, "StartsPart", &enum_case_StartsPart_value);

	zval enum_case_Paragraph_value;
	zend_string *enum_case_Paragraph_value_str = zend_string_init("paragraph", strlen("paragraph"), 1);
	ZVAL_STR(&enum_case_Paragraph_value, enum_case_Paragraph_value_str);
	zend_enum_add_case_cstr(class_entry, "Paragraph", &enum_case_Paragraph_value);

	zval enum_case_LeftMargin_value;
	zend_string *enum_case_LeftMargin_value_str = zend_string_init("left_margin", strlen("left_margin"), 1);
	ZVAL_STR(&enum_case_LeftMargin_value, enum_case_LeftMargin_value_str);
	zend_enum_add_case_cstr(class_entry, "LeftMargin", &enum_case_LeftMargin_value);

	zval enum_case_RightInline_value;
	zend_string *enum_case_RightInline_value_str = zend_string_init("right_inline", strlen("right_inline"), 1);
	ZVAL_STR(&enum_case_RightInline_value, enum_case_RightInline_value_str);
	zend_enum_add_case_cstr(class_entry, "RightInline", &enum_case_RightInline_value);

	zval enum_case_Indent_value;
	zend_string *enum_case_Indent_value_str = zend_string_init("indent", strlen("indent"), 1);
	ZVAL_STR(&enum_case_Indent_value, enum_case_Indent_value_str);
	zend_enum_add_case_cstr(class_entry, "Indent", &enum_case_Indent_value);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Locale(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Locale", class_Citeprocx_Locale_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE;
#endif

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Style(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Style", class_Citeprocx_Style_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE;
#endif

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Cite(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Cite", class_Citeprocx_Cite_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_id_default_value;
	ZVAL_UNDEF(&property_id_default_value);
	zend_string *property_id_name = zend_string_init("id", sizeof("id") - 1, true);
	zend_declare_typed_property(class_entry, property_id_name, &property_id_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_id_name, true);

	zval property_locator_default_value;
	ZVAL_UNDEF(&property_locator_default_value);
	zend_string *property_locator_name = zend_string_init("locator", sizeof("locator") - 1, true);
	zend_declare_typed_property(class_entry, property_locator_name, &property_locator_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING|MAY_BE_NULL));
	zend_string_release_ex(property_locator_name, true);

	zval property_label_default_value;
	ZVAL_UNDEF(&property_label_default_value);
	zend_string *property_label_name = zend_string_init("label", sizeof("label") - 1, true);
	zend_declare_typed_property(class_entry, property_label_name, &property_label_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING|MAY_BE_NULL));
	zend_string_release_ex(property_label_name, true);

	zval property_prefix_default_value;
	ZVAL_UNDEF(&property_prefix_default_value);
	zend_string *property_prefix_name = zend_string_init("prefix", sizeof("prefix") - 1, true);
	zend_declare_typed_property(class_entry, property_prefix_name, &property_prefix_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING|MAY_BE_NULL));
	zend_string_release_ex(property_prefix_name, true);

	zval property_suffix_default_value;
	ZVAL_UNDEF(&property_suffix_default_value);
	zend_string *property_suffix_name = zend_string_init("suffix", sizeof("suffix") - 1, true);
	zend_declare_typed_property(class_entry, property_suffix_name, &property_suffix_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING|MAY_BE_NULL));
	zend_string_release_ex(property_suffix_name, true);

	zval property_authors_default_value;
	ZVAL_UNDEF(&property_authors_default_value);
	zend_string *property_authors_name = zend_string_init("authors", sizeof("authors") - 1, true);
	zend_string *property_authors_class_Citeprocx_Authors = zend_string_init("Citeprocx\\Authors", sizeof("Citeprocx\\Authors")-1, 1);
	zend_declare_typed_property(class_entry, property_authors_name, &property_authors_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_authors_class_Citeprocx_Authors, 0, 0));
	zend_string_release_ex(property_authors_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Citation(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Citation", class_Citeprocx_Citation_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_cites_default_value;
	ZVAL_UNDEF(&property_cites_default_value);
	zend_string *property_cites_name = zend_string_init("cites", sizeof("cites") - 1, true);
	zend_declare_typed_property(class_entry, property_cites_name, &property_cites_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_cites_name, true);

	zval property_note_default_value;
	ZVAL_UNDEF(&property_note_default_value);
	zend_string *property_note_name = zend_string_init("note", sizeof("note") - 1, true);
	zend_declare_typed_property(class_entry, property_note_name, &property_note_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_LONG));
	zend_string_release_ex(property_note_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Entry(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Entry", class_Citeprocx_Entry_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_id_default_value;
	ZVAL_UNDEF(&property_id_default_value);
	zend_string *property_id_name = zend_string_init("id", sizeof("id") - 1, true);
	zend_declare_typed_property(class_entry, property_id_name, &property_id_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_id_name, true);

	zval property_text_default_value;
	ZVAL_UNDEF(&property_text_default_value);
	zend_string *property_text_name = zend_string_init("text", sizeof("text") - 1, true);
	zend_declare_typed_property(class_entry, property_text_name, &property_text_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_text_name, true);

	zval property_label_default_value;
	ZVAL_UNDEF(&property_label_default_value);
	zend_string *property_label_name = zend_string_init("label", sizeof("label") - 1, true);
	zend_declare_typed_property(class_entry, property_label_name, &property_label_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_label_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Rendered(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Rendered", class_Citeprocx_Rendered_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_citation_default_value;
	ZVAL_UNDEF(&property_citation_default_value);
	zend_string *property_citation_name = zend_string_init("citation", sizeof("citation") - 1, true);
	zend_declare_typed_property(class_entry, property_citation_name, &property_citation_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_citation_name, true);

	zval property_entry_default_value;
	ZVAL_UNDEF(&property_entry_default_value);
	zend_string *property_entry_name = zend_string_init("entry", sizeof("entry") - 1, true);
	zend_declare_typed_property(class_entry, property_entry_name, &property_entry_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_entry_name, true);

	zval property_label_default_value;
	ZVAL_UNDEF(&property_label_default_value);
	zend_string *property_label_name = zend_string_init("label", sizeof("label") - 1, true);
	zend_declare_typed_property(class_entry, property_label_name, &property_label_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_label_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Changes(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Changes", class_Citeprocx_Changes_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_citations_default_value;
	ZVAL_UNDEF(&property_citations_default_value);
	zend_string *property_citations_name = zend_string_init("citations", sizeof("citations") - 1, true);
	zend_declare_typed_property(class_entry, property_citations_name, &property_citations_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_citations_name, true);

	zval property_entries_default_value;
	ZVAL_UNDEF(&property_entries_default_value);
	zend_string *property_entries_name = zend_string_init("entries", sizeof("entries") - 1, true);
	zend_declare_typed_property(class_entry, property_entries_name, &property_entries_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_entries_name, true);

	zval property_order_default_value;
	ZVAL_UNDEF(&property_order_default_value);
	zend_string *property_order_name = zend_string_init("order", sizeof("order") - 1, true);
	zend_declare_typed_property(class_entry, property_order_name, &property_order_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_BOOL));
	zend_string_release_ex(property_order_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Run(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Run", class_Citeprocx_Run_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_text_default_value;
	ZVAL_UNDEF(&property_text_default_value);
	zend_string *property_text_name = zend_string_init("text", sizeof("text") - 1, true);
	zend_declare_typed_property(class_entry, property_text_name, &property_text_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_text_name, true);

	zval property_looks_default_value;
	ZVAL_UNDEF(&property_looks_default_value);
	zend_string *property_looks_name = zend_string_init("looks", sizeof("looks") - 1, true);
	zend_declare_typed_property(class_entry, property_looks_name, &property_looks_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_looks_name, true);

	zval property_link_default_value;
	ZVAL_UNDEF(&property_link_default_value);
	zend_string *property_link_name = zend_string_init("link", sizeof("link") - 1, true);
	zend_declare_typed_property(class_entry, property_link_name, &property_link_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_STRING));
	zend_string_release_ex(property_link_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Versions(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Versions", class_Citeprocx_Versions_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_main_default_value;
	ZVAL_UNDEF(&property_main_default_value);
	zend_string *property_main_name = zend_string_init("main", sizeof("main") - 1, true);
	zend_string *property_main_class_Citeprocx_Version = zend_string_init("Citeprocx\\Version", sizeof("Citeprocx\\Version")-1, 1);
	zend_declare_typed_property(class_entry, property_main_name, &property_main_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_main_class_Citeprocx_Version, 0, 0));
	zend_string_release_ex(property_main_name, true);

	zval property_original_default_value;
	ZVAL_UNDEF(&property_original_default_value);
	zend_string *property_original_name = zend_string_init("original", sizeof("original") - 1, true);
	zend_declare_typed_property(class_entry, property_original_name, &property_original_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY|MAY_BE_NULL));
	zend_string_release_ex(property_original_name, true);

	zval property_transliteration_default_value;
	ZVAL_UNDEF(&property_transliteration_default_value);
	zend_string *property_transliteration_name = zend_string_init("transliteration", sizeof("transliteration") - 1, true);
	zend_declare_typed_property(class_entry, property_transliteration_name, &property_transliteration_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY|MAY_BE_NULL));
	zend_string_release_ex(property_transliteration_name, true);

	zval property_translation_default_value;
	ZVAL_UNDEF(&property_translation_default_value);
	zend_string *property_translation_name = zend_string_init("translation", sizeof("translation") - 1, true);
	zend_declare_typed_property(class_entry, property_translation_name, &property_translation_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY|MAY_BE_NULL));
	zend_string_release_ex(property_translation_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Languages(void)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Languages", class_Citeprocx_Languages_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_READONLY_CLASS;
#endif

	zval property_transliterations_default_value;
	ZVAL_UNDEF(&property_transliterations_default_value);
	zend_string *property_transliterations_name = zend_string_init("transliterations", sizeof("transliterations") - 1, true);
	zend_declare_typed_property(class_entry, property_transliterations_name, &property_transliterations_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_transliterations_name, true);

	zval property_translations_default_value;
	ZVAL_UNDEF(&property_translations_default_value);
	zend_string *property_translations_name = zend_string_init("translations", sizeof("translations") - 1, true);
	zend_declare_typed_property(class_entry, property_translations_name, &property_translations_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_translations_name, true);

	zval property_sorting_default_value;
	ZVAL_UNDEF(&property_sorting_default_value);
	zend_string *property_sorting_name = zend_string_init("sorting", sizeof("sorting") - 1, true);
	zend_declare_typed_property(class_entry, property_sorting_name, &property_sorting_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_MASK(MAY_BE_ARRAY));
	zend_string_release_ex(property_sorting_name, true);

	zval property_persons_default_value;
	ZVAL_UNDEF(&property_persons_default_value);
	zend_string *property_persons_name = zend_string_init("persons", sizeof("persons") - 1, true);
	zend_string *property_persons_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_persons_name, &property_persons_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_persons_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_persons_name, true);

	zval property_institutions_default_value;
	ZVAL_UNDEF(&property_institutions_default_value);
	zend_string *property_institutions_name = zend_string_init("institutions", sizeof("institutions") - 1, true);
	zend_string *property_institutions_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_institutions_name, &property_institutions_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_institutions_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_institutions_name, true);

	zval property_titles_default_value;
	ZVAL_UNDEF(&property_titles_default_value);
	zend_string *property_titles_name = zend_string_init("titles", sizeof("titles") - 1, true);
	zend_string *property_titles_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_titles_name, &property_titles_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_titles_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_titles_name, true);

	zval property_journals_default_value;
	ZVAL_UNDEF(&property_journals_default_value);
	zend_string *property_journals_name = zend_string_init("journals", sizeof("journals") - 1, true);
	zend_string *property_journals_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_journals_name, &property_journals_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_journals_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_journals_name, true);

	zval property_publishers_default_value;
	ZVAL_UNDEF(&property_publishers_default_value);
	zend_string *property_publishers_name = zend_string_init("publishers", sizeof("publishers") - 1, true);
	zend_string *property_publishers_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_publishers_name, &property_publishers_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_publishers_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_publishers_name, true);

	zval property_places_default_value;
	ZVAL_UNDEF(&property_places_default_value);
	zend_string *property_places_name = zend_string_init("places", sizeof("places") - 1, true);
	zend_string *property_places_class_Citeprocx_Versions = zend_string_init("Citeprocx\\Versions", sizeof("Citeprocx\\Versions")-1, 1);
	zend_declare_typed_property(class_entry, property_places_name, &property_places_default_value, ZEND_ACC_PUBLIC|ZEND_ACC_READONLY, NULL, (zend_type) ZEND_TYPE_INIT_CLASS(property_places_class_Citeprocx_Versions, 0, MAY_BE_NULL));
	zend_string_release_ex(property_places_name, true);

	return class_entry;
}

static zend_class_entry *register_class_Citeprocx_Document(zend_class_entry *class_entry_Countable, zend_class_entry *class_entry_IteratorAggregate, zend_class_entry *class_entry_ArrayAccess)
{
	zend_class_entry ce, *class_entry;

	INIT_NS_CLASS_ENTRY(ce, "Citeprocx", "Document", class_Citeprocx_Document_methods);
#if (PHP_VERSION_ID >= 80400)
	class_entry = zend_register_internal_class_with_flags(&ce, NULL, ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE);
#else
	class_entry = zend_register_internal_class_ex(&ce, NULL);
	class_entry->ce_flags |= ZEND_ACC_FINAL|ZEND_ACC_NO_DYNAMIC_PROPERTIES|ZEND_ACC_NOT_SERIALIZABLE;
#endif
	zend_class_implements(class_entry, 3, class_entry_Countable, class_entry_IteratorAggregate, class_entry_ArrayAccess);

	return class_entry;
}
