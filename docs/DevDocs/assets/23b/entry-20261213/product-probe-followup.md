# 23B-1 产品探针补齐与 macOS dispatch 入口

本次同分支续批不 commit/push，不改 Runtime/ABI/registry/根 README 披露。macOS 尚未 dispatch，不宣称三平台完成。

## macOS 手动入口

23B-1-FIX2 调度修复：独立 `23b-macos-probe.yml` 未被 GitHub 注册（dispatch 404），已删除，避免误用；产品探针原步骤迁入已有 `ollvm-probe.yml` 的 `product-arm64` job，复用原脚本及隔离路径初始化，原 `macos-arm64` job 保持不变。中枢在分支包含本次改动后使用 `gh workflow run ollvm-probe.yml --ref codex/23a-ollvm-probe` 调度。这里只准备入口，未执行 dispatch，不 commit/push，不改产品或 maintenance/workspace-gates。

[已注册工作流 ollvm-probe.yml 的 product-arm64 job](../../../../../.github/workflows/ollvm-probe.yml)只有 workflow_dispatch，权限 contents:read，macos-15 ARM64，Cargo jobs=2、顺序构建 core/Runtime。中枢负责 dispatch；工作流会记录 run URL、job、attempt、checkout HEAD、runner、Xcode/SDK，失败也上传日志与逐文件 SHA256 artifact manifest，产物完整与否由 verdict.json 标识，不以上传成功当通过。

[准备脚本](prepare-macos-product.py)只接受归档 LLVM 23.1.7_1 arm64_sequoia bottle 的 SHA256 与 23A 工具内容摘要；缺少时直接从固定 GHCR blob 获取并校验，不滚动 brew install/upgrade。源码按固定 commit 物化，重现 CMake+只观测补丁，复核补丁、282 文件及应用后树身份；重建插件后将本次受控插件/链接器/依赖清单编译进本 checkout 的核心并归档该 CI-local manifest。只允许固定 bottle 与 OS 动态依赖，其他依赖不匹配直接失败，不动态接受未知版本。该清单生成是隔离 CI 工具交付步骤，不是产品运行时任意插件入口。

[真实 CLI 探针](probe-cli.py)实际执行 `bun .../main.ts build`（即 xiao build 外壳），不是用协议请求替代 CLI。三样本×O0–O3×七集合逐行成功或明确 OBF-007/008 拒绝，成功者运行并逐字节比较 stdout/stderr/exit；保存错误码、运行 hex、完整 EXE 摘要、内嵌身份校验、固定 seed 复现、不同 seed 差异与 cache_hit。能力拒绝样本省略环境授权，通过 std.env.get 的真实能力拒绝路径，未增加 CLI 任意能力掩码。缺/坏插件、预算、零生效拒绝均验证旧 EXE 和公开 IR/成功缓存保持。

macOS 资源监控从“尚未实现所以直接拒绝”改为 `/bin/ps -axo pgid=,rss=` 的隔离进程组 RSS 采样；解析或监控失败仍 OBF-007，超时/超限终止进程组并收割。采样不能宣称内核严格瞬时上限，macOS 真实监控验证仍待本工作流执行。Windows 上 RSS 文本解析单测及既有进程预算单测通过不算 macOS 平台通过。

## Windows/Linux 三样本完整产品矩阵

[Windows 96 行](windows-three-product-matrix.json)、[Linux 96 行](linux-three-product-matrix.json)均完成：每平台 3 样本×4 O级×（7非空集合+1普通基线）。每平台混淆 84 行：31 成功、48 零生效 OBF-008、5 预算 OBF-007；普通基线 12 成功。控制流成功8/拒绝20，能力拒绝成功12/拒绝16，除零成功11/拒绝17。没有把含 SUB 的零生效算成功，没有调高预算。

成功产物随后独立重新运行，字节证据见 [Windows stdout/stderr/exit](windows-three-runtime-bytes.json)、[Linux stdout/stderr/exit](linux-three-runtime-bytes.json)，包括每行错误码和 EXE 摘要；拒绝产物重新核验旧 sentinel 与无新 IR。这些是实际产品核心构建、实际后端/链接和真实 EXE 执行；与 macOS 新增 CLI 探针的入口范围分开。

## 缓存与真实故障

前批 seed/源码/O级/pass miss、同内容路径变化 hit 证据保留。新增 [Windows Runtime/链接输入缓存](windows-material-cache.json)、[Linux 修复后缓存](linux-material-cache-fixed.json)：对 Runtime 归档副本添加不被使用的原生对象，只改变归档内容身份，不改 Runtime 源码或 ABI；归档变化 miss、恢复 hit；额外链接对象变化 miss、恢复 hit，实际程序输出/exit 保持。Linux 首次脚本提供非空链接参数后不再自动查询 native-static-libs，遗漏系统库而链接失败，保留 [首次失败摘要](linux-material-cache.json)；修复探针保留原有有序系统库清单后完成，不绕过产品验证。

新增真实故障插件 [源码](fault-plugin.cpp)、[构建/运行脚本](probe-real-faults.py)、[Windows 证据](windows-real-opt-faults.json)、[Linux 证据](linux-real-opt-faults.json)：实际固定 opt 加载同 SDK 编译的隔离故障插件，运行不存在 pass 注册、abort 崩溃和错误返回类型 IR+verify；均非零，无后端/链接，旧 sentinel 不变。Windows 崩溃/非法 IR 为异常退出，Linux SIGABRT；原始 stderr hex 和插件/源码摘要保留。这是**真实 opt 进程证据，不是已被产品签名/清单接受的故障插件**，不能声称产品身份预检曾接受坏插件。前批产品缺插件/错 ABI 格式摘要拒绝/零生效/锁定发布旧 EXE 保持证据继续有效。

## 仍未完成

- macOS 实际 dispatch/run/artifact 与三平台最终签收；固定依赖在新 runner 不可用时只报告阻断，不替换来源。
- 所有工具/插件/SDK/补丁清单逐项重建配套核心后的成功 cache miss；本次实测扩展到 Runtime 和链接输入，不能称全物料矩阵完成。
- 真正错 ABI/架构插件通过配套清单后加载的产品进程注入；产品故意在摘要预检拒绝，不为测试加入绕过。
- 配套插件在产品管线内注册失败/崩溃/非法 IR 的端到端稳定诊断映射与无后端调用证据；独立 opt 故障探针不能代替。
- 并发/断电持久性、完整签名/来源闭包及具名独立差异复核。

本机真实 CLI 验证另记录于 windows-cli*.json：首次 debug Runtime 的环境样本因现有组件验证观察到未登记 concurrency 而拒绝；不改 Runtime/ABI、不绕过校验。release Runtime 重新构建后普通能力拒绝基线成功，混淆环境遍历样本仍出现产品错误，保留失败，不将其写成 CLI 成功。macOS workflow 使用 release Runtime；其结果必须由中枢实际执行后回填。

具体失败文件：[debug Runtime 首次 CLI](windows-cli-probe.json)、[release Runtime 环境遍历 CLI](windows-cli-release-probe.json)、[release Runtime 无遍历 CLI](windows-cli-release2-probe.json)。后两者普通控制流及环境拒绝基线成功，控制流 FLA 成功，环境 FLA 返回 X11-PROTOCOL-007；简化为直接 get 调用后仍复现，未将失败改记为预算/零生效。该 CLI 场景与旧协议夹具 caps=0 的 denied 样本不同，不能拿旧矩阵代替。

对该失败另做一次直接驱动器诊断，定位为 Windows `CoffLinkEvidence::read` 的“MSVC 链接映射或映像身份无效”，不是 Runtime 能力错误或混淆零生效。临时诊断测试已移除；未放宽映像/map 绑定校验，未改 Runtime。该阻断仍待修复并重跑，macOS 不使用 COFF map，但仍须独立执行。

本次检查：Windows 混淆相关 codegen 11 passed（2 个仅供子进程调用的 fixture ignored）、driver 3 passed；相关 all-targets clippy -D warnings、fmt、actionlint、新 Python 脚本语法、docs/usedocs/layout/diff 检查通过。macOS 资源函数仅完成解析边界本地测试，真机采样仍待 dispatch；工作流任一产品错误使 job 失败，verdict 不给完成回执。
