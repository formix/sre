include(FetchContent)

# Catch2 v3, pinned (docs/DESIGN.md, "Language / build").
FetchContent_Declare(Catch2
    URL https://github.com/catchorg/Catch2/archive/refs/tags/v3.8.1.tar.gz
    URL_HASH SHA256=18b3f70ac80fccc340d8c6ff0f339b2ae64944782f8d2fca2bd705cf47cadb79
    SYSTEM
    FIND_PACKAGE_ARGS 3.8)
FetchContent_MakeAvailable(Catch2)

add_executable(sre_tests
    core/test_food.cpp
    core/test_result.cpp
    core/test_rng.cpp
    core/test_types.cpp
    store/test_galaxy_store.cpp)
target_link_libraries(sre_tests PRIVATE sre_core sre_store sre_warnings Catch2::Catch2WithMain)

include(Catch)
catch_discover_tests(sre_tests)

# No plain int/short/long/unsigned in the game sources (docs/DESIGN.md).
find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME integer_types
    COMMAND Python3::Interpreter ${CMAKE_CURRENT_SOURCE_DIR}/check_integer_types.py
            ${PROJECT_SOURCE_DIR}/src)
