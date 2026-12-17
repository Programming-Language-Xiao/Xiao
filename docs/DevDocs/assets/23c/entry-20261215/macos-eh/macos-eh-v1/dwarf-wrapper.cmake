cmake_minimum_required(VERSION 3.20)
project(eh_candidate C CXX)
add_subdirectory("/Users/runner/work/_temp/23c-macos-eh-50091427118-1/prepare-work/observed-source" fixed-source)
target_compile_options(Obfuscator PRIVATE -stdlib=libc++ -fexceptions -fdwarf-exceptions)
