# 三平台获取与复跑

## Windows：已构建并加载

MSYS2 UCRT64 `mingw-w64-ucrt-x86_64-{llvm,clang}-23.1.7-1`，包 SHA256 `ad51260e12e064c8e503d6dcf71932ee087d57ad293c1a0f5aec3297f7571d32`（llvm 主包，与包站一致）。本机原只有 GCC，新装包及依赖下载约307 MiB，安装约1440 MiB。`LLVM_ENABLE_PLUGINS=ON`、RTTI=ON、EH=OFF，PassPlugin.h 存在。CMake 约43秒；6并行构建约数分钟，时间非正式性能基线。

源码隔离在 `D:/Temp/xiao-23a/xollvm`，应用 `xollvm-cmake.patch`：先 `separate_arguments` 再 `add_definitions`。初次失败日志保留 windows-build.log；有效日志 windows-build-patched.log。使用 UCRT64 gcc/g++、Ninja、匹配 LLVM_DIR、Release、OBF_ENABLE_RDTSC_STRETCH=OFF。不要修改安装 SDK 的插件开关。有效 DLL SHA256 见 windows/tools.json。GNU opt 加载 GNU DLL，生成 MSVC triple IR，再 MSVC clang23 后端/链接真实 MSVC Runtime；这是隔离工具边界方案，绝非将 GNU DLL 加载到 MSVC opt。

```powershell
$env:Path='D:/Program Dev/msys64/ucrt64/bin;'+$env:Path
cmake -S D:/Temp/xiao-23a/xollvm -B D:/Temp/xiao-23a-fix/build-ucrt -G Ninja '-DLLVM_DIR=D:/Program Dev/msys64/ucrt64/lib/cmake/llvm' '-DCMAKE_C_COMPILER=D:/Program Dev/msys64/ucrt64/bin/gcc.exe' '-DCMAKE_CXX_COMPILER=D:/Program Dev/msys64/ucrt64/bin/g++.exe' -DOBF_ENABLE_RDTSC_STRETCH=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build D:/Temp/xiao-23a-fix/build-ucrt -j 6
```

MSVC 官方 SDK 仍禁用插件。若未来必须单一 MSVC 工具身份，用固定 LLVM23.1.7 源码 SHA256 `dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c` 构建专用 opt：`LLVM_EXTERNAL_PROJECTS=Obfuscator`、`LLVM_EXTERNAL_OBFUSCATOR_SOURCE_DIR=<fixed source>`、`LLVM_OBFUSCATOR_LINK_INTO_TOOLS=ON`、Release、X86、禁 tests/examples/benchmarks，构建 opt 及所需工具；AES stub 必须显式外部 clang23 防依赖循环。静态注册路径不需要 load-pass-plugin。预计预留20–40 GiB、8核0.5–3小时（估算，未实测）；完整 clang SDK 预留更多。预编译只接受同一构建的 opt、SDK、插件/静态扩展及源码/补丁/依赖摘要，不能混用未知 release 附件。LLVM Apache+exception，xollvm 来源问题见 licenses.md，未授权产品分发。

## Linux：精确发行包与错误尝试

官方资产 `LLVM-23.1.7-Linux-X64.tar.zst`，1201033408字节，SHA256 `bfee2ae6c504a25959214f4af7bfaa7e29b4aaef54f98f59daa3385449c5baf0`；发布源码身份 clang commit `6532c21545b74e8dbc62183785d397da73e2442e`。`download-linux.py` 分段下载后完整校验；解包约12 GiB。Python3.14 zstd 解码须 window_log_max=31。完整解包后才配置，不能读半解包树。

apt.llvm.org resolute-23 当前为 `1:23.1.8~++20261201073802+07d1eed783f3…`，不是23.1.7；安装/初次误配日志保留但排除通过证据。第一次官方 SDK 构建未禁 RTTI 导致 GenericOptionValue typeinfo 未定义，保留 linux-rtti-mismatch。有效重跑必须按 `build-linux.sh` 指定绝对 SDK 路径及 `-fno-rtti`，插件不链接 apt 的 libLLVM。最终日志和 linux/ 目录裁定实际结果。下载/源码/对象全部在 /root，未入仓库。

## macOS ARM64：未执行

当前 Homebrew `llvm`/别名 llvm@23 为23.1.7 revision1；tap Git `8fac0c3db36fad448a546a0d8240fd4431b4f7f6`，formula SHA256 `7ed039724643469769b2e24e8c5168f72ab81b28764df7810c89747d1d076799`，arm64_sequoia bottle SHA256 `c93fada41d7af629c53e6db771d2f64e77ff1a8c9b1b19fdb59bab5003c329a8`。这些是当天 API 元数据，不是本机安装证据。滚动 `brew install llvm` 后必须检查精确版本，不符即失败；长期复现应归档上述 formula/bottle 和依赖闭包，或使用固定源码 SHA256 自建 Release AArch64 SDK。

CI 用 macos-15 ARM64，执行 `ci-probe.sh`，保存 uname/Xcode/SDK/deployment target、llvm-config RTTI/EH/插件配置、源码/补丁、构建/加载日志、otool 依赖、签名与 quarantine、工具/插件摘要、矩阵及原始字节输出。RTTI=OFF 时须追加 `-fno-rtti`，遵从实际 SDK；不能复制 Linux .so。源码备选同 Windows 静态扩展参数，目标 AArch64。预计源码构建20–40 GiB/0.5–3小时，未测。真实 Xiao IR 与 Runtime 必须在 macOS host 生成，禁止只改 Windows target triple 冒充。

本批无 macOS 主机、无远程 CI run URL；脚本仅准备，不代表通过。仓库旧 B2/B6 的 brew llvm@21 与本任务无关。包来源：[MSYS2](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-llvm)、[LLVM release](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.7)、[Homebrew API](https://formulae.brew.sh/api/formula/llvm.json)。
