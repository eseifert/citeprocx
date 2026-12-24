PHP_ARG_ENABLE([citeprocx],
  [whether to enable citeprocx],
  [AS_HELP_STRING([--enable-citeprocx], [Enable citations in the Citation Style Language])],
  [no])

PHP_ARG_WITH([citeprocx-library],
  [for the static library of citeprocx],
  [AS_HELP_STRING([--with-citeprocx-library=FILE],
    [Link this libciteprocx.a instead of building it with Cargo])],
  [no],
  [no])

if test "$PHP_CITEPROCX" != "no"; then
  AS_VAR_IF([PHP_CITEPROCX_LIBRARY], [no], [
    AC_PATH_PROG([CARGO], [cargo], [no])
    AS_VAR_IF([CARGO], [no],
      [AC_MSG_ERROR([Rust is needed, see https://rustup.rs, or --with-citeprocx-library])])
    CITEPROCX_LIBRARY='$(top_builddir)/rust/release-package/libciteprocx_ffi.a'
  ], [
    AS_IF([test ! -f "$PHP_CITEPROCX_LIBRARY"],
      [AC_MSG_ERROR([there is no file $PHP_CITEPROCX_LIBRARY])])
    CITEPROCX_LIBRARY=$PHP_CITEPROCX_LIBRARY
  ])
  PHP_SUBST([CARGO])
  PHP_SUBST([CITEPROCX_LIBRARY])

  dnl Nothing of the library is visible to other extensions. With musl, GCC links its
  dnl unwinder statically, because small images such as Alpine do not have it.
  AS_CASE([$host_os],
    [darwin*], [CITEPROCX_FLAGS="-Wl,-dead_strip -Wl,-exported_symbol,_get_module"],
    [linux-musl*], [CITEPROCX_FLAGS="-Wl,--gc-sections -Wl,--exclude-libs,ALL -Wc,-static-libgcc"],
    [linux*], [CITEPROCX_FLAGS="-Wl,--gc-sections -Wl,--exclude-libs,ALL"],
    [CITEPROCX_FLAGS=])
  CITEPROCX_SHARED_LIBADD="$CITEPROCX_FLAGS \$(CITEPROCX_LIBRARY) -lm"
  CITEPROCX_SHARED_DEPENDENCIES='$(CITEPROCX_LIBRARY)'
  PHP_SUBST([CITEPROCX_SHARED_LIBADD])
  PHP_SUBST([CITEPROCX_SHARED_DEPENDENCIES])

  PHP_NEW_EXTENSION([citeprocx],
    [citeprocx.c cache.c style.c values.c document.c],
    [$ext_shared],,
    [-DZEND_ENABLE_STATIC_TSRMLS_CACHE=1 -std=gnu11 -fvisibility=hidden -Wall -Wextra -Wno-unused-parameter])
  PHP_ADD_INCLUDE([$ext_srcdir/../../crates/ffi/include])
  PHP_ADD_EXTENSION_DEP(citeprocx, hash)
  PHP_ADD_EXTENSION_DEP(citeprocx, json)
  PHP_ADD_EXTENSION_DEP(citeprocx, spl)
  PHP_ADD_MAKEFILE_FRAGMENT
fi
