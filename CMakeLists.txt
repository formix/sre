cmake_minimum_required(VERSION 3.28)

project(sre
    VERSION 0.1.0
    DESCRIPTION "Solar Realms Elite 0.994b for Linux"
    LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
# No C++20 modules: skip the dependency scan (its GCC flags also confuse clang-tidy).
set(CMAKE_CXX_SCAN_FOR_MODULES OFF)

# Text catalog compiled in (docs/DESIGN.md, "Text").
set(SRE_TEXT_SET "original" CACHE STRING "Text catalog: original or rewritten")
set_property(CACHE SRE_TEXT_SET PROPERTY STRINGS original rewritten)
if(NOT SRE_TEXT_SET MATCHES "^(original|rewritten)$")
    message(FATAL_ERROR "SRE_TEXT_SET must be 'original' or 'rewritten', not '${SRE_TEXT_SET}'")
endif()

option(SRE_CLANG_TIDY "Run clang-tidy on the game sources while compiling" OFF)
option(SRE_BUILD_TESTS "Build the unit tests" ON)

# Warnings for every project target (cpp20-coding-rules.md: warnings are errors).
add_library(sre_warnings INTERFACE)
target_compile_options(sre_warnings INTERFACE
    -Wall -Wextra -Wpedantic
    -Wconversion -Wsign-conversion -Wsign-compare
    -Wshadow -Wnon-virtual-dtor -Wold-style-cast -Woverloaded-virtual
    -Werror)

find_package(SQLite3 REQUIRED)
find_package(Python3 REQUIRED COMPONENTS Interpreter)

add_subdirectory(src)

if(SRE_BUILD_TESTS)
    enable_testing()
    add_subdirectory(tests)
endif()

# Formatting (.clang-format): "format" rewrites the sources, "format-check"
# fails on any difference.
find_program(CLANG_FORMAT clang-format)
if(CLANG_FORMAT)
    file(GLOB_RECURSE SRE_FORMAT_FILES CONFIGURE_DEPENDS
        ${PROJECT_SOURCE_DIR}/src/*.hpp ${PROJECT_SOURCE_DIR}/src/*.cpp
        ${PROJECT_SOURCE_DIR}/tests/*.hpp ${PROJECT_SOURCE_DIR}/tests/*.cpp)
    add_custom_target(format
        COMMAND ${CLANG_FORMAT} -i ${SRE_FORMAT_FILES}
        COMMENT "Formatting the sources")
    add_custom_target(format-check
        COMMAND ${CLANG_FORMAT} --dry-run --Werror ${SRE_FORMAT_FILES}
        COMMENT "Checking the formatting")
endif()
