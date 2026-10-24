include(GNUInstallDirs)

if(SRE_CLANG_TIDY)
    find_program(CLANG_TIDY clang-tidy REQUIRED)
    set(SRE_TIDY_COMMAND ${CLANG_TIDY})
endif()

set(SRE_LOCALE_DIR "${CMAKE_INSTALL_FULL_LOCALEDIR}" CACHE PATH
    "Where the installed program looks for its gettext catalogs")
set(SRE_GENERATED ${CMAKE_CURRENT_BINARY_DIR}/generated)
configure_file(app/version.hpp.in ${SRE_GENERATED}/app/version.hpp @ONLY)

# English fallback texts of the chosen set (src/ui/text.hpp).
set(SRE_TEXT_SOURCE ${PROJECT_SOURCE_DIR}/data/locale/${SRE_TEXT_SET}/en.po)
add_custom_command(
    OUTPUT ${SRE_GENERATED}/ui/text_fallback.cpp
    COMMAND Python3::Interpreter ${PROJECT_SOURCE_DIR}/cmake/po_fallback.py
            ${SRE_TEXT_SOURCE} ${SRE_GENERATED}/ui/text_fallback.cpp
    DEPENDS ${SRE_TEXT_SOURCE} ${PROJECT_SOURCE_DIR}/cmake/po_fallback.py
    COMMENT "Compiling the ${SRE_TEXT_SET} English texts")

# Galaxy names offered by `sre reset`.
set(SRE_NAMES_SOURCE ${PROJECT_SOURCE_DIR}/data/galaxy-names.txt)
add_custom_command(
    OUTPUT ${SRE_GENERATED}/app/galaxy_names.cpp
    COMMAND Python3::Interpreter ${PROJECT_SOURCE_DIR}/cmake/embed_lines.py
            ${SRE_NAMES_SOURCE} ${SRE_GENERATED}/app/galaxy_names.cpp
            app/galaxy_names.hpp sre::app::galaxy_names
    DEPENDS ${SRE_NAMES_SOURCE} ${PROJECT_SOURCE_DIR}/cmake/embed_lines.py
    COMMENT "Compiling the galaxy names")

# gettext catalogs of the chosen set, one per language, in the build tree
# (run with SRE_LOCALE_DIR=<build>/locale to use them before installing).
find_program(MSGFMT msgfmt)
if(MSGFMT)
    file(GLOB SRE_PO_FILES CONFIGURE_DEPENDS ${PROJECT_SOURCE_DIR}/data/locale/${SRE_TEXT_SET}/*.po)
    set(SRE_MO_FILES)
    foreach(po ${SRE_PO_FILES})
        get_filename_component(language ${po} NAME_WE)
        set(mo ${PROJECT_BINARY_DIR}/locale/${language}/LC_MESSAGES/sre.mo)
        add_custom_command(
            OUTPUT ${mo}
            COMMAND ${CMAKE_COMMAND} -E make_directory ${PROJECT_BINARY_DIR}/locale/${language}/LC_MESSAGES
            COMMAND ${MSGFMT} --check -o ${mo} ${po}
            DEPENDS ${po}
            COMMENT "Compiling the ${language} catalog")
        list(APPEND SRE_MO_FILES ${mo})
        install(FILES ${mo} DESTINATION ${CMAKE_INSTALL_LOCALEDIR}/${language}/LC_MESSAGES)
    endforeach()
    add_custom_target(sre_catalogs ALL DEPENDS ${SRE_MO_FILES})
endif()

# core: game rules only (no input/output, no SQLite, no terminal).
add_library(sre_core STATIC
    core/civil_war.cpp
    core/coordinator.cpp
    core/empire.cpp
    core/expenses.cpp
    core/food.cpp
    core/galaxy.cpp
    core/game_error.cpp
    core/maintenance.cpp
    core/population.cpp
    core/production.cpp
    core/spending.cpp
    core/rng.cpp
    core/turn.cpp)
target_include_directories(sre_core PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(sre_core PRIVATE sre_warnings)

# store: SQLite persistence of the core types.
add_library(sre_store STATIC
    store/database.cpp
    store/galaxy_store.cpp
    store/store_error.cpp)
target_link_libraries(sre_store PUBLIC sre_core SQLite::SQLite3 PRIVATE sre_warnings)

# ui: terminal, texts and formatting.
add_library(sre_ui STATIC
    ui/console.cpp
    ui/cp437.cpp
    ui/format.cpp
    ui/terminal.cpp
    ui/text.cpp)
target_include_directories(sre_ui PUBLIC ${SRE_GENERATED})
target_link_libraries(sre_ui PUBLIC sre_core PRIVATE sre_warnings)

# Generated sources: built without clang-tidy and the project warnings.
add_library(sre_generated STATIC
    ${SRE_GENERATED}/ui/text_fallback.cpp
    ${SRE_GENERATED}/app/galaxy_names.cpp)
target_include_directories(sre_generated PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(sre_generated PUBLIC sre_core)

# app: the "sre" program.
add_executable(sre
    app/galaxy_lock.cpp
    app/main.cpp
    app/paths.cpp
    app/reset.cpp
    app/screens.cpp
    app/session.cpp
    app/spending_screen.cpp)
target_link_libraries(sre PRIVATE sre_core sre_store sre_ui sre_generated sre_warnings)
install(TARGETS sre RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})

if(SRE_CLANG_TIDY)
    set_target_properties(sre_core sre_store sre_ui sre PROPERTIES CXX_CLANG_TIDY "${SRE_TIDY_COMMAND}")
endif()
