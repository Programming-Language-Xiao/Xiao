# 复跑与命令记录

隔离源码：D:/Temp/xiao-23a/xollvm；Windows build：D:/Temp/xiao-23a/build-win；Linux build：/root/xiao-23a-build。完整 SDK 配置/摘要见 identity-windows.json。源码 commit/tree 也在该文件；upstream 保存所审构建脚本快照，licenses 保存许可原文。SDK/插件二进制未 vendoring。

Windows 在 vcvars64.bat 初始化 MSVC 后：

```bat
cmake -S D:/Temp/xiao-23a/xollvm -B D:/Temp/xiao-23a/build-win -G Ninja -DLLVM_DIR=D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/lib/cmake/llvm -DCMAKE_BUILD_TYPE=Release
cmake --build D:/Temp/xiao-23a/build-win -j 4
python docs/DevDocs/assets/23a-ollvm/entry-20261213/probe.py
```

Windows configure 成功不代表有 pass：日志明确 ignored，ninja no work。加载不存在 DLL 的 opt/llc 均非零；未证明有效 Windows DLL 的加载行为。

Linux 必须显式选择 Ubuntu-26.04（默认是 docker-desktop）。初始 llvm-21-dev 缺失，CMake 错用了继承 PATH 中 Windows SDK；linux-configure.log/linux-build.log 保留该无效尝试，不能算 Linux 插件结果。随后 apt 安装 llvm-21-dev（日志 linux-apt.log），确认 SDK 为 /usr/lib/llvm-21/include：

```sh
cmake -S /mnt/d/Temp/xiao-23a/xollvm -B /root/xiao-23a-build -G Ninja -DLLVM_DIR=/usr/lib/llvm-21/lib/cmake/llvm -DCMAKE_C_COMPILER=clang-21 -DCMAKE_CXX_COMPILER=clang++-21 -DOBF_ENABLE_RDTSC_STRETCH=OFF
cmake --build /root/xiao-23a-build -j 6
python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/linux-probe.py
```

linux-configure-dev.log/linux-build-dev.log 是有效构建。上游源码没有修改。rdtscStretch 编译关闭，只是探针构建选项，不是产品功能配置。依赖安装与编译期间有 WSL 冷启动，初始 /tmp 构建不持久；有效构建移至 /root。

eshard 两次 clone：第一次 curl28 连接 github.com:443 超时，第二次 Recv failure: Connection was reset。仅取得 API/CMake/许可证信息，未编译；不把取源码失败算 API 不兼容。

collect.py 为本机身份归档脚本，probe.py 为 Windows 验证，linux-probe.py 为 Linux 变换/执行；路径按本机布局固定。运行脚本会覆盖本目录同名回执，复跑须另建 entry 保存原证据。缺插件不应跳过检查后报告通过：linux-probe.py 的 blocked 记录是缺证，绝非成功。
