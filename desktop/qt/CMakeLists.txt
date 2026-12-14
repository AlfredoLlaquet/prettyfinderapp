# SPDX-License-Identifier: GPL-3.0-or-later
find_package(Qt6 6.4 REQUIRED COMPONENTS Widgets Svg)
find_package(SQLite3 REQUIRED)
add_library(prettyfinder-desktop STATIC
    application.cpp language.cpp runtime.cpp workerclient.cpp mainwindow.cpp resultnavigation.cpp searchstatus.cpp buttonicons.cpp
    resultstore.cpp resultbrowser.cpp searchpump.cpp previewpane.cpp pdfpane.cpp performancesettings.cpp credits.cpp)
target_include_directories(prettyfinder-desktop PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")
target_compile_features(prettyfinder-desktop PUBLIC cxx_std_17)
target_link_libraries(prettyfinder-desktop PUBLIC Qt6::Widgets PRIVATE Qt6::Svg SQLite::SQLite3)
target_compile_definitions(prettyfinder-desktop PRIVATE
    PF_VERSION="${PROJECT_VERSION}")
if(MSVC)
    target_compile_options(prettyfinder-desktop PRIVATE /utf-8)
endif()

qt_add_resources(prettyfinder-desktop pretty_finder_art
    PREFIX "/art" FILES RSC_PrettyFinder_ico.png RSC_PrettyFinder_logo.png
    icons/folder-open.svg icons/search.svg icons/circle-stop.svg icons/pause.svg icons/resume.svg
    icons/sliders-horizontal.svg icons/list.svg icons/external-link.svg
    icons/chevrons-down.svg icons/chevron-down.svg icons/chevron-up.svg icons/chevrons-up.svg)

# Link the texts into the application as well as installing the distribution's
# notices. The license dialog is available even in an unpackaged build tree.
get_filename_component(repo_root "${CMAKE_CURRENT_SOURCE_DIR}/../.." ABSOLUTE)
file(GLOB_RECURSE component_licenses CONFIGURE_DEPENDS "${repo_root}/LICENSES/*")
set(word_reader_license "${repo_root}/bridge/acwrd2tx/LICENSE")
set_source_files_properties("${word_reader_license}" PROPERTIES QT_RESOURCE_ALIAS "LICENSES/AcWrd2Tx.txt")
qt_add_resources(prettyfinder-desktop pretty_finder_licenses
    PREFIX "/licenses" BASE "${repo_root}"
    FILES "${repo_root}/LICENSE" "${repo_root}/NOTICE.md" "${word_reader_license}" ${component_licenses})

qt_add_executable(prettyfinder main.cpp)
target_link_libraries(prettyfinder PRIVATE prettyfinder-desktop)
if(MSVC)
    target_compile_options(prettyfinder PRIVATE /utf-8)
endif()
