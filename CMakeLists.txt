cmake_minimum_required(VERSION 3.22)
project(Kaon VERSION 0.1.0 LANGUAGES C)

find_program(CARGO cargo REQUIRED)
set(cargo_target "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(profile "$<IF:$<CONFIG:Debug>,debug,release>")
set(artifacts "${cargo_target}/${profile}")
set(library "${artifacts}/${CMAKE_SHARED_LIBRARY_PREFIX}kaon${CMAKE_SHARED_LIBRARY_SUFFIX}")
if(MSVC)
    set(import_library "${artifacts}/kaon.dll.lib")
elseif(WIN32)
    set(import_library "${artifacts}/libkaon.dll.a")
endif()

# Cargo tracks Rust inputs. Always invoke it so changes to transitive inputs
# and the lockfile are seen even when the C sources have not changed.
add_custom_target(kaon ALL
    COMMAND "${CARGO}" build --target-dir "${cargo_target}"
            "$<$<NOT:$<CONFIG:Debug>>:--release>"
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    BYPRODUCTS "${library}" ${import_library}
    COMMAND_EXPAND_LISTS VERBATIM USES_TERMINAL)

add_library(kaon_api INTERFACE)
add_library(Kaon::Kaon ALIAS kaon_api)
add_dependencies(kaon_api kaon)
target_include_directories(kaon_api INTERFACE include)
if(WIN32)
    target_link_libraries(kaon_api INTERFACE "${import_library}")
else()
    target_link_libraries(kaon_api INTERFACE "${library}")
endif()

add_executable(counter examples/counter/main.c)
target_compile_features(counter PRIVATE c_std_11)
target_link_libraries(counter PRIVATE Kaon::Kaon)
set_target_properties(counter PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${artifacts}")

include(CTest)
if(BUILD_TESTING)
    foreach(test IN ITEMS text events forms selectors windows tree)
        add_executable(kaon_${test}_test tests/${test}.c)
        target_compile_features(kaon_${test}_test PRIVATE c_std_11)
        target_link_libraries(kaon_${test}_test PRIVATE Kaon::Kaon)
        set_target_properties(kaon_${test}_test PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${artifacts}")
        add_test(NAME kaon_${test} COMMAND kaon_${test}_test)
    endforeach()
    enable_language(CXX)
    foreach(test IN ITEMS ownership elements)
        add_executable(${test} tests/${test}.cpp)
        target_compile_features(${test} PRIVATE cxx_std_11)
        target_link_libraries(${test} PRIVATE Kaon::Kaon)
        set_target_properties(${test} PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${artifacts}")
        add_test(NAME kaon_${test} COMMAND ${test})
    endforeach()
    add_test(NAME kaon_dom COMMAND "${CARGO}" test --lib --target-dir "${cargo_target}"
        "$<$<NOT:$<CONFIG:Debug>>:--release>"
        WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}" COMMAND_EXPAND_LISTS)
endif()

find_program(DOTNET dotnet)
set(dotnet_available OFF)
if(DOTNET)
    execute_process(COMMAND "${DOTNET}" --version
        WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
        OUTPUT_VARIABLE dotnet_version OUTPUT_STRIP_TRAILING_WHITESPACE ERROR_QUIET)
    if(dotnet_version VERSION_GREATER_EQUAL 10)
        set(dotnet_available ON)
    endif()
endif()
option(KAON_BUILD_DOTNET "Build the .NET bindings and C# counter" ${dotnet_available})
if(KAON_BUILD_DOTNET)
    if(NOT dotnet_available)
        message(FATAL_ERROR "KAON_BUILD_DOTNET requires the .NET 10 SDK or newer")
    endif()
    set(dotnet_artifacts "${CMAKE_CURRENT_BINARY_DIR}/dotnet")
    set(dotnet_project "examples/counter-csharp/Kaon.Counter.csproj")
    if(BUILD_TESTING)
        set(dotnet_project "Kaon.slnx")
        set(dotnet_tests "${dotnet_artifacts}/bin/Kaon.Tests/${profile}/Kaon.Tests.dll")
        add_test(NAME kaon_dotnet COMMAND "${DOTNET}" "${dotnet_tests}")
        option(KAON_TEST_GUI "Run tests that open native windows" OFF)
        if(KAON_TEST_GUI)
            foreach(mode IN ITEMS ui ui-error ui-forms ui-main ui-explicit ui-navigation swatchbook)
                string(REPLACE "-" "_" test "kaon_dotnet_${mode}")
                add_test(NAME ${test} COMMAND "${DOTNET}" "${dotnet_tests}" "--${mode}")
                set_tests_properties(${test} PROPERTIES TIMEOUT 30 RUN_SERIAL TRUE)
            endforeach()
        endif()
    endif()
    add_custom_target(kaon_dotnet ALL
        # The Visual Studio developer shell exports Platform for native builds.
        COMMAND "${CMAKE_COMMAND}" -E env --unset=Platform "${DOTNET}" build "${dotnet_project}"
                --configuration "$<IF:$<CONFIG:Debug>,Debug,Release>"
                --artifacts-path "${dotnet_artifacts}"
                "-p:KaonNativeLibrary=${library}"
        WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
        VERBATIM USES_TERMINAL)
    add_dependencies(kaon_dotnet kaon)
endif()
