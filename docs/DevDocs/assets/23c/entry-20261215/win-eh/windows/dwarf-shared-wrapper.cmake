cmake_minimum_required(VERSION 3.20)
project(eh_candidate C CXX)
add_subdirectory("D:/Temp/23c-win-eh-7d77764c/source" fixed-source)
target_compile_options(Obfuscator PRIVATE -stdlib=libstdc++ -frtti -fexceptions -fdwarf-exceptions)
