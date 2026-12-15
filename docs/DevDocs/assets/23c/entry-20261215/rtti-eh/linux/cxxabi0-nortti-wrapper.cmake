cmake_minimum_required(VERSION 3.20)
project(candidate C CXX)
add_subdirectory("/root/23c1e-linux/source" fixed-source)
target_compile_options(Obfuscator PRIVATE -fno-rtti -U_GLIBCXX_USE_CXX11_ABI -D_GLIBCXX_USE_CXX11_ABI=0)
