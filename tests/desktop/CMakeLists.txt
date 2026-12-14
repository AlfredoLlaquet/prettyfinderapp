find_package(Qt6 REQUIRED COMPONENTS Test)
find_package(Python3 REQUIRED COMPONENTS Interpreter)

add_executable(prettyfinder-gui-tests gui_tests.cpp gui_appearance.cpp gui_icon.cpp gui_capture.cpp gui_search_stream.cpp)
set_target_properties(prettyfinder-gui-tests PROPERTIES AUTOMOC ON)
target_compile_features(prettyfinder-gui-tests PRIVATE cxx_std_17)
target_link_libraries(prettyfinder-gui-tests PRIVATE prettyfinder-desktop Qt6::Test)
if(MSVC)
    target_compile_options(prettyfinder-gui-tests PRIVATE /utf-8)
endif()
if(APPLE)
    enable_language(OBJCXX)
    set_target_properties(prettyfinder-gui-tests PROPERTIES OBJCXX_STANDARD 17 OBJCXX_STANDARD_REQUIRED ON)
    target_sources(prettyfinder-gui-tests PRIVATE picker_mac.mm)
    target_link_libraries(prettyfinder-gui-tests PRIVATE "-framework AppKit")
elseif(WIN32)
    target_sources(prettyfinder-gui-tests PRIVATE picker_win.cpp gui_capture_win.cpp)
    target_link_libraries(prettyfinder-gui-tests PRIVATE user32 gdi32)
endif()

add_test(NAME native-desktop-gui
    COMMAND "${Python3_EXECUTABLE}" "${CMAKE_CURRENT_SOURCE_DIR}/gui_matrix.py"
        --tester "$<TARGET_FILE:prettyfinder-gui-tests>"
        --worker "${PRETTY_FINDER_WORKER_EXECUTABLE}"
        --output "${CMAKE_BINARY_DIR}/gui-evidence")
set_tests_properties(native-desktop-gui PROPERTIES TIMEOUT 900 LABELS "desktop;native")
