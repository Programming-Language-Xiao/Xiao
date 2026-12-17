cmake_minimum_required(VERSION 3.20)
project(eh_candidate C CXX)
add_subdirectory("/root/xiao-23c-eh-m6et0lce/source" fixed-source)
target_compile_options(Obfuscator PRIVATE -fno-rtti -fexceptions -D_GLIBCXX_USE_CXX11_ABI=1 -fdwarf-exceptions)
