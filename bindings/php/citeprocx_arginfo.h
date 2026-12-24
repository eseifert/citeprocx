/* This is a generated file, edit citeprocx.stub.php instead.
 * Stub hash: b05ed3d123ec041967a4742b9867fd3f2d57c977 */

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
ZEND_METHOD(Citeprocx_Style, warnings);
ZEND_METHOD(Citeprocx_Style, locales);
ZEND_METHOD(Citeprocx_Style, modules);
ZEND_METHOD(Citeprocx_Style, withModules);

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
	ZEND_ME(Citeprocx_Style, warnings, arginfo_class_Citeprocx_Style_warnings, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, locales, arginfo_class_Citeprocx_Style_locales, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, modules, arginfo_class_Citeprocx_Style_modules, ZEND_ACC_PUBLIC)
	ZEND_ME(Citeprocx_Style, withModules, arginfo_class_Citeprocx_Style_withModules, ZEND_ACC_PUBLIC)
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
