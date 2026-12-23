# find_package(citeprocx) defines the target citeprocx::citeprocx, with the C
# and the C++ header. It takes the shared library if there is one, unless
# citeprocx_USE_STATIC_LIBS is set.
get_filename_component(_citeprocx_prefix "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)

if(WIN32)
  # The shared library is linked through its import library.
  set(_citeprocx_shared citeprocx.dll.lib libciteprocx.dll.a)
  set(_citeprocx_static citeprocx.lib libciteprocx.a)
else()
  set(_citeprocx_shared
      "${CMAKE_SHARED_LIBRARY_PREFIX}citeprocx${CMAKE_SHARED_LIBRARY_SUFFIX}")
  set(_citeprocx_static libciteprocx.a)
endif()
if(citeprocx_USE_STATIC_LIBS)
  set(_citeprocx_names ${_citeprocx_static})
else()
  set(_citeprocx_names ${_citeprocx_shared} ${_citeprocx_static})
endif()

find_library(citeprocx_LIBRARY NAMES ${_citeprocx_names}
  PATHS "${_citeprocx_prefix}"
  PATH_SUFFIXES lib lib64 "lib/${CMAKE_LIBRARY_ARCHITECTURE}"
  NO_DEFAULT_PATH)
find_path(citeprocx_INCLUDE_DIR citeprocx.h
  PATHS "${_citeprocx_prefix}/include" NO_DEFAULT_PATH)
mark_as_advanced(citeprocx_LIBRARY citeprocx_INCLUDE_DIR)

include(FindPackageHandleStandardArgs)
find_package_handle_standard_args(citeprocx
  REQUIRED_VARS citeprocx_LIBRARY citeprocx_INCLUDE_DIR
  VERSION_VAR citeprocx_VERSION)

if(citeprocx_FOUND AND NOT TARGET citeprocx::citeprocx)
  add_library(citeprocx::citeprocx UNKNOWN IMPORTED)
  set_target_properties(citeprocx::citeprocx PROPERTIES
    IMPORTED_LOCATION "${citeprocx_LIBRARY}"
    INTERFACE_INCLUDE_DIRECTORIES "${citeprocx_INCLUDE_DIR}")
  get_filename_component(_citeprocx_file "${citeprocx_LIBRARY}" NAME)
  if(_citeprocx_file IN_LIST _citeprocx_static)
    # The pkg-config file lists what the Rust standard library needs.
    get_filename_component(_citeprocx_lib_dir "${citeprocx_LIBRARY}" DIRECTORY)
    file(STRINGS "${_citeprocx_lib_dir}/pkgconfig/citeprocx.pc" _citeprocx_libs
      REGEX "^Libs.private:")
    string(REGEX REPLACE "^Libs.private: *" "" _citeprocx_libs "${_citeprocx_libs}")
    separate_arguments(_citeprocx_libs)
    # CMake writes names in the way that the linker expects.
    list(TRANSFORM _citeprocx_libs REPLACE "^-l" "")
    set_property(TARGET citeprocx::citeprocx PROPERTY
      INTERFACE_LINK_LIBRARIES "${_citeprocx_libs}")
  endif()
endif()
