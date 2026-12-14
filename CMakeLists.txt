# SPDX-License-Identifier: GPL-3.0-or-later
cmake_minimum_required(VERSION 3.21)
project(PrettyFinder VERSION 0.5.0 LANGUAGES CXX)

include(GNUInstallDirs)
include(CTest)
find_package(Qt6 6.4 REQUIRED COMPONENTS Widgets)
qt_standard_project_setup()
find_package(Python3 3.9 REQUIRED COMPONENTS Interpreter)
find_program(CARGO_EXECUTABLE cargo REQUIRED)

if(NOT CMAKE_CONFIGURATION_TYPES AND NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build type" FORCE)
endif()
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bin")
if(APPLE)
    # The source install uses the build host's Qt. The DMG builder relocates these libraries inside the app.
    set(CMAKE_INSTALL_RPATH_USE_LINK_PATH TRUE)
endif()
add_subdirectory(desktop/qt)

set(icon_master "${PROJECT_SOURCE_DIR}/desktop/qt/RSC_PrettyFinder_ico.png")
set(icon_dir "${PROJECT_BINARY_DIR}/icons")
set(icon_sizes 16 22 24 32 48 64 96 128 256 512 1024)
set(icon_files "${icon_dir}/prettyfinder.ico" "${icon_dir}/prettyfinder.icns")
foreach(size IN LISTS icon_sizes)
    list(APPEND icon_files "${icon_dir}/${size}.png")
endforeach()
add_executable(prettyfinder-icon-sizes EXCLUDE_FROM_ALL packaging/scale-icon.cpp)
set_target_properties(prettyfinder-icon-sizes PROPERTIES AUTOMOC OFF AUTOUIC OFF)
target_link_libraries(prettyfinder-icon-sizes PRIVATE Qt6::Gui)
add_custom_command(OUTPUT ${icon_files}
    COMMAND "${CMAKE_COMMAND}" -E make_directory "${icon_dir}"
    COMMAND prettyfinder-icon-sizes "${icon_master}" "${icon_dir}" ${icon_sizes}
    COMMAND "${Python3_EXECUTABLE}" "${PROJECT_SOURCE_DIR}/packaging/icons.py" "${icon_dir}"
    DEPENDS prettyfinder-icon-sizes "${icon_master}" packaging/icons.py
    VERBATIM)
add_custom_target(prettyfinder-icons ALL DEPENDS ${icon_files})
add_dependencies(prettyfinder prettyfinder-icons)

set(worker_name "prettyfinder-worker${CMAKE_EXECUTABLE_SUFFIX}")
set(worker_dir "${CMAKE_RUNTIME_OUTPUT_DIRECTORY}")
if(CMAKE_CONFIGURATION_TYPES)
    string(APPEND worker_dir "/$<CONFIG>")
endif()
set(PRETTY_FINDER_WORKER_EXECUTABLE "${worker_dir}/${worker_name}")
set(cargo_dir "${CMAKE_BINARY_DIR}/cargo")
set(cargo_profile "$<IF:$<CONFIG:Debug>,dev,release>")
set(cargo_artifact_dir "$<IF:$<CONFIG:Debug>,debug,release>")
add_custom_target(prettyfinder-worker ALL
    COMMAND "${CARGO_EXECUTABLE}" build --locked --profile "${cargo_profile}"
            --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/bridge/Cargo.toml"
            --target-dir "${cargo_dir}"
    COMMAND "${CMAKE_COMMAND}" -E make_directory "${worker_dir}"
    COMMAND "${CMAKE_COMMAND}" -E copy_if_different
            "${cargo_dir}/${cargo_artifact_dir}/${worker_name}" "${PRETTY_FINDER_WORKER_EXECUTABLE}"
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    VERBATIM USES_TERMINAL)

set(rust_notices "${CMAKE_BINARY_DIR}/rust-licenses")
add_custom_command(
    OUTPUT "${rust_notices}/DEPENDENCIES.md"
    COMMAND "${Python3_EXECUTABLE}" "${CMAKE_CURRENT_SOURCE_DIR}/tools/source_bundle.py"
            --notices-only "${rust_notices}"
    DEPENDS tools/source_bundle.py bridge/Cargo.lock bridge/Cargo.toml bridge/acwrd2tx/Cargo.toml bridge/acwrd2tx/LICENSE
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    VERBATIM)
add_custom_target(prettyfinder-notices ALL DEPENDS "${rust_notices}/DEPENDENCIES.md")
add_dependencies(prettyfinder prettyfinder-worker prettyfinder-notices)

if(APPLE)
    # Keep the binary named prettyfinder inside the human-readable Finder bundle.
    set_target_properties(prettyfinder PROPERTIES MACOSX_BUNDLE FALSE)
    set(contents "Pretty Finder.app/Contents")
    set(app_bindir "${contents}/MacOS")
    set(app_docdir "${contents}/Resources/licenses")
    configure_file(cmake/Info.plist.in Info.plist @ONLY)
    install(FILES "${CMAKE_BINARY_DIR}/Info.plist" DESTINATION "${contents}")
    install(FILES "${icon_dir}/prettyfinder.icns" DESTINATION "${contents}/Resources")
    install(FILES packaging/MACOS.txt DESTINATION "${contents}/Resources")
else()
    set(app_bindir "${CMAKE_INSTALL_BINDIR}")
    set(app_docdir "${CMAKE_INSTALL_DATADIR}/doc/prettyfinder")
    if(WIN32)
        enable_language(C RC)
        set_target_properties(prettyfinder PROPERTIES WIN32_EXECUTABLE TRUE)
        configure_file(cmake/windows.rc.in windows.rc @ONLY)
        target_sources(prettyfinder PRIVATE "${CMAKE_BINARY_DIR}/windows.rc")
        # Keep the Explorer entry point independent of Qt so it can locate the installed runtime.
        add_executable(prettyfinder-launcher WIN32 packaging/windows-launcher.c "${CMAKE_BINARY_DIR}/windows.rc")
        set_target_properties(prettyfinder-launcher PROPERTIES OUTPUT_NAME "prettyfinder"
            RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/launcher" AUTOMOC OFF AUTOUIC OFF)
        target_compile_definitions(prettyfinder-launcher PRIVATE $<$<COMPILE_LANGUAGE:RC>:PRETTY_FINDER_LAUNCHER>)
        target_link_libraries(prettyfinder-launcher PRIVATE user32)
        add_dependencies(prettyfinder-launcher prettyfinder-icons)
        set_source_files_properties("${CMAKE_BINARY_DIR}/windows.rc" TARGET_DIRECTORY prettyfinder prettyfinder-launcher
                PROPERTIES OBJECT_DEPENDS "${icon_dir}/prettyfinder.ico")
        if(MINGW)
            target_compile_options(prettyfinder-launcher PRIVATE $<$<COMPILE_LANGUAGE:C>:-finput-charset=UTF-8>)
            target_link_options(prettyfinder-launcher PRIVATE -municode)
        elseif(MSVC)
            target_compile_options(prettyfinder-launcher PRIVATE $<$<COMPILE_LANGUAGE:C>:/utf-8>)
        endif()
        install(TARGETS prettyfinder-launcher RUNTIME DESTINATION ".")
        install(FILES packaging/WINDOWS.txt DESTINATION ".")
    else()
        install(FILES packaging/org.thecrumbs.PrettyFinder.desktop
                DESTINATION "${CMAKE_INSTALL_DATADIR}/applications")
        foreach(size IN LISTS icon_sizes)
            install(FILES "${icon_dir}/${size}.png" RENAME prettyfinder.png
                    DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/${size}x${size}/apps")
        endforeach()
    endif()
endif()

# Desktop installers also collect the native runtime notices before assembly.
set(qt_version "${Qt6_VERSION}")
configure_file(cmake/NATIVE-COMPONENTS.md.in NATIVE-COMPONENTS.md @ONLY)
install(TARGETS prettyfinder RUNTIME DESTINATION "${app_bindir}")
install(PROGRAMS "${PRETTY_FINDER_WORKER_EXECUTABLE}" DESTINATION "${app_bindir}")
install(FILES LICENSE NOTICE.md "${CMAKE_BINARY_DIR}/NATIVE-COMPONENTS.md"
        DESTINATION "${app_docdir}")
install(FILES bridge/acwrd2tx/LICENSE DESTINATION "${app_docdir}/LICENSES" RENAME AcWrd2Tx.txt)
install(DIRECTORY LICENSES/ DESTINATION "${app_docdir}/LICENSES")
install(DIRECTORY "${rust_notices}/" DESTINATION "${app_docdir}/LICENSES/rust")

if(BUILD_TESTING)
    add_subdirectory(tests/desktop)
endif()
