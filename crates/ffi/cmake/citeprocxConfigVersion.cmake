# The pkg-config file knows the version. Before 1.0.0, every minor version can
# be incompatible.
get_filename_component(_citeprocx_prefix "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)
find_file(_citeprocx_pc citeprocx.pc
  PATHS "${_citeprocx_prefix}"
  PATH_SUFFIXES lib/pkgconfig lib64/pkgconfig
    "lib/${CMAKE_LIBRARY_ARCHITECTURE}/pkgconfig"
  NO_DEFAULT_PATH)
set(PACKAGE_VERSION 0)
if(_citeprocx_pc)
  file(STRINGS "${_citeprocx_pc}" _citeprocx_version REGEX "^Version:")
  string(REGEX MATCH "[0-9][^ ]*" PACKAGE_VERSION "${_citeprocx_version}")
endif()
unset(_citeprocx_pc CACHE)

string(REGEX MATCH "^(0\\.[0-9]+|[0-9]+)" _citeprocx_series "${PACKAGE_VERSION}")
string(REGEX MATCH "^(0\\.[0-9]+|[0-9]+)" _citeprocx_wanted
  "${PACKAGE_FIND_VERSION}")
if(PACKAGE_FIND_VERSION STREQUAL "")
  set(PACKAGE_VERSION_COMPATIBLE TRUE)
elseif(PACKAGE_VERSION VERSION_LESS PACKAGE_FIND_VERSION)
  set(PACKAGE_VERSION_COMPATIBLE FALSE)
elseif(_citeprocx_series STREQUAL _citeprocx_wanted)
  set(PACKAGE_VERSION_COMPATIBLE TRUE)
endif()
if(PACKAGE_VERSION VERSION_EQUAL PACKAGE_FIND_VERSION)
  set(PACKAGE_VERSION_EXACT TRUE)
endif()
