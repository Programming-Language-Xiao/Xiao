# 23B-1-FIX2/3：observer 清单与 COFF/map

## 失败归因与身份边界

[run 49143538600](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49143538600)，attempt 1、product-arm64、HEAD `456543dfb37427ac40e56aec425277d62edfe632`，prepare 在 `sdk-tool` 摘要处失败；下载的 prepare.log 确认发生于插件构建之前，sdk-tool 是 `llvm-config`。因此不能将这次失败仅归因为统计插件 SHA256；不接受 runner 上同版本不同字节，也不删校验后继续。

核对原工作区：Windows/Linux 已是统计补丁插件（Windows `b3ac7b56d0bbf2585c8098af675250283c8557e5e6637fe903eb53b19b90f3ea`，Linux `c48b517f4c225279d5f987ecfab9f8f4662159786a27213a140c8fcf346a8b5a`），含 CMake+observation 补丁及应用后树；macOS 仍是旧插件身份。修复前的三份清单完整保留于 `manifest-history/*-before-fix3.json`，只作为审计历史，不由产品读取。

现在三平台产品默认清单显式带 `manifest_variant=23b-observer-v1`、`parameters_version=1`、`build_state`。核心同时精确校验变体、参数版本、ready 状态、两个补丁摘要及顺序、282 文件清单 SHA256 和应用后树 SHA256；旧清单不能冒充 observer。身份及缓存包含该变体，参数仍固定 sub(loop=1)→bcf(prob=100,loop=1)→fla(minBlocks=2)、seed 十进制 uint64，资源策略不变。

## macOS 受控构建变体

没有 macOS 新统计插件实物摘要时不虚构“ready”清单。仓库 macOS observer 模板为 `requires-controlled-build`，无旧插件文件条目，直接编译该模板的产品混淆请求失败关闭。`prepare-macos-product.py` 必须：

1. 下载固定 LLVM 23.1.7_1 arm64_sequoia GHCR bottle，校验 `c93fada41d7af629c53e6db771d2f64e77ff1a8c9b1b19fdb59bab5003c329a8`；把 disposable runner 旧安装移到隔离工作目录留证据，再将精确 bottle 提取到其固定 install name，不接受旧 runner 的 relocated llvm-config。
2. 从该已验证 bottle 的文件生成逐项工具 SHA256，并在构建前归档；未按旧 23A 文件哈希忽略差异，而是使用固定包内容身份重新建立 observer 工具身份。动态依赖仍只允许该固定 LLVM 安装与 OS，其他依赖拒绝。
3. 固定 commit 物化、应用 CMake 和只观测补丁，严格比较已有 source-files/source-identity/补丁字节；生成器不改源码或计数语义。重建插件，登记实际插件/链接器/依赖 SHA256，重查所有文件未被替换后将 `ready` manifest 编译进本 checkout 的 xiao-core。
4. 工作流构建前 `cmp` 产品读取的 manifest 与 artifact 中保存的 compiled manifest；运行期继续逐文件摘要预检，插件没有任意覆盖入口。该 CI 产物清单是本次受控构建身份，不是已发布签名工具包。macOS 真实重建/插件摘要和三平台最终签收仍须中枢重新 dispatch 后回填。

固定来源 tree、282 文件摘要、统计补丁摘要均未变化，无需伪造更新 `source-files.json`/`source-identity.json`。原 236 文件来源不可证、独立来源签收 0/282 保留；新增的是产品 observer 变体与受控打包身份，引用[原风险接受](../../23a-ollvm/entry-20261213-fix2/source-risk-acceptance.json)，不扩大为来源证明或发布授权。

## Windows COFF/map 修复

实际保存映像/map 定位到 LLD `/Brepro`：PE timestamp 为内容派生值，map 却为 `Timestamp is 00000000 (Repro mode)`，既有严格绑定校验正确拒绝。只在混淆分支把链接参数改为 `/timestamp:0`，PE/map 真实时间戳均为零，保留解析、地址范围、符号来源、映像/map 内容摘要全部校验；没有放宽 verifier 或改 Runtime/ABI。临时拷贝诊断代码已移除。

[Windows 实际 CLI 复跑](windows-fix3-cli.json)使用 release Runtime；控制流、环境能力拒绝、除零均重新构建与运行，内嵌身份读回、同 seed/不同 seed、缓存及缺/坏插件/预算/零生效记录在摘要中。[Linux 实际 observer 构建](linux-fix3-observer.json)完成三样本与种子复现。[Windows 新身份失败注入](windows-fix3-injections.json)、[Linux 新身份失败注入](linux-fix3-injections.json)验证缺/错插件、零生效和 Windows 锁定发布失败后旧 EXE 保持。

## 剩余项

macOS 尚未执行本修复，固定 bottle 的运行依赖或签名/runner 不兼容必须继续报告失败，不能降级来源。全物料（每个工具/插件/SDK/补丁变体）成功重建 cache miss，以及产品接受配套身份之后的真实故障插件崩溃/非法 IR 端到端矩阵仍未齐；先前真实 opt 故障探针不冒充该产品矩阵。独立差异审阅、签名/来源闭包、断电/并发发布签收仍未完成。无 commit/push，不改 Runtime/ABI/registry/根 README 披露。
