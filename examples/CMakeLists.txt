# Builds the examples with an installed library:
#   cmake -S examples -B build -DCMAKE_PREFIX_PATH=/where/it/is/installed
#   cmake --build build
cmake_minimum_required(VERSION 3.16)
project(citeprocx_examples LANGUAGES C CXX)
find_package(citeprocx 0.5 REQUIRED)

set(CMAKE_C_STANDARD 99)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
add_executable(cite_c c/cite.c)
add_executable(cite_cpp cpp/cite.cpp)
target_link_libraries(cite_c PRIVATE citeprocx::citeprocx)
target_link_libraries(cite_cpp PRIVATE citeprocx::citeprocx)
