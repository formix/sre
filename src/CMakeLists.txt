if(SRE_CLANG_TIDY)
    find_program(CLANG_TIDY clang-tidy REQUIRED)
    set(SRE_TIDY_COMMAND ${CLANG_TIDY})
endif()

configure_file(app/version.hpp.in ${CMAKE_CURRENT_BINARY_DIR}/generated/app/version.hpp @ONLY)

# core: game rules only (no input/output, no SQLite, no terminal).
add_library(sre_core STATIC
    core/food.cpp
    core/game_error.cpp
    core/rng.cpp)
target_include_directories(sre_core PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(sre_core PRIVATE sre_warnings)

# store: SQLite persistence of the core types.
add_library(sre_store STATIC
    store/database.cpp
    store/galaxy_store.cpp
    store/store_error.cpp)
target_link_libraries(sre_store PUBLIC sre_core SQLite::SQLite3 PRIVATE sre_warnings)

# app: the "sre" program.
add_executable(sre app/main.cpp)
target_include_directories(sre PRIVATE ${CMAKE_CURRENT_BINARY_DIR}/generated)
target_link_libraries(sre PRIVATE sre_core sre_store sre_warnings)

if(SRE_CLANG_TIDY)
    set_target_properties(sre_core sre_store sre PROPERTIES CXX_CLANG_TIDY "${SRE_TIDY_COMMAND}")
endif()
