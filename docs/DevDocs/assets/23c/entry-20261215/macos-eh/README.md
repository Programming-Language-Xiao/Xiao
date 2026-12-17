# 23C-MACOS-EH · macOS arm64 装载探针

首跑已执行（run `50091427118`，HEAD `2fd3e01f`，macos-15 arm64）：固定基线 success，`-fdwarf-exceptions` 候选构建+实际 CLI success；`-fsjlj-exceptions` 在 Darwin arm64 的 clang-23 插件构建崩溃，`not_run`，未形成 EH 装载负例；probe 因 SJLJ 非 success/rejected 输出 `complete=false`、`evidence_valid=true`，workflow 门禁失败但 bounded 证据已保存至 [macos-eh-v1/README.md](macos-eh-v1/README.md)。真实 EH 装载负例仍来自 WSL [eh-probe](../eh-probe/README.md)；Windows EH 负例与跨模块传播仍待。临时 push 触发已移除，workflow 仅 `workflow_dispatch`。

工作流在 `macos-15` 上要求 Darwin arm64，总时限 120 分钟，CMake/Ninja/Cargo 串行，
构建用 `-j 2`。它把运行提交所需的文件从 Git 归档解到 Runner 临时目录，再调用现有
prepare。prepare 按固定 bottle、LLD 和依赖闭包获取 LLVM 23.1.7，检出
`fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`，应用受审的 CMake 与 observer 补丁并核验 282 个文件。
原始签收与来源限制沿用冻结回执。[工作流](../../../../../../.github/workflows/ollvm-macos-eh.yml) ·
[prepare](../../../23b/entry-20261213/prepare-macos-product.py) · [冻结来源](../../../23b/entry-20261213/source-identity.json)

固定插件先通过普通 Runtime 下的 plain 和 O0 FLA 冷构建，给后续拒绝提供一份可核对的成功缓存。
控制样本使用既有 `control.xiao`，运行须逐字节输出 `0\n0\n1\n1\n`、stderr 为空、退出 0。EH 候选
使用同一固定源码、libc++、RTTI、arm64 和 Release 配置，wrapper 只在目标上选用
`-fdwarf-exceptions` 或 `-fsjlj-exceptions` 并保留 EH。两套候选全量编译命令、Mach-O 架构、导出、
未定义 EH 符号和依赖 install name 都入回执。候选须匹配固定依赖，隔离 core 使用的清单
只替换插件路径和 SHA-256。[实际 CLI 探针](macos/probe-macos-eh.py) · [命令](commands.md)

| 结果 | 实际验证口径 |
| --- | --- |
| `success` | plain 和 FLA 运行逐字一致。FLA 变换计数为正，内嵌身份绑定当前 core、插件及 Runtime。首次 miss，重复 hit，身份、EXE SHA 与成功缓存检查通过 |
| `rejected` | 候选完整构建且经过匹配清单。实际 CLI 退出 2，返回 `OBF-004/005` 的 `obfuscation` 阶段。独立固定 `opt` 的 dyld 日志指出候选所需的未定义 EH 符号。旧 EXE、逐文件缓存 SHA、无新 IR/BC 或 staging 的断言通过 |
| `not_run` | configure、插件构建或候选核心构建失败或超时，CLI 未到达，保留原始退出或诊断 |
| `failed` | 其他装载、身份、语义、工具、预算或保护异常，保留原始记录 |

独立 `opt` 使用与产品相同的固定工具和清理后的环境，只定位装载原因。CMake 的 AES bitcode、
独立诊断 IR 与 CLI 暂存各在自己的目录。固定基线和 DWARF 必须成功，SJLJ 必须有经过核验的
`success` 或 `rejected`，整轮才 `complete=true`。SJLJ 成功时 `eh_loader_negative_observed=false`。
仅有 prepare、编译失败、预检拒绝或通用 `OBF-004/005` 的收据无法确立 EH 负例。
[核验脚本](macos/verify-macos-eh.py)

中枢可推送到 `codex/23a-ollvm-probe` 触发临时分支规则，GitHub 可用时也可手动 dispatch。
每次上传 `ollvm-macos-eh-<run>-<attempt>`，保留 30 天。收尾和上传在失败时也运行。
上传目录只接收已扫描的 UTF-8 证据，单文件小于 1 MiB，最多 256 个文件，合计不超过 16 MiB。
私钥、符号链接、二进制、过大文件等仅记入 `omitted.json`，会使整轮保持 incomplete。
构建树、候选插件、core 和 EXE 留在临时 Runner 上。若 Runner 未启动或整个 job 已被强制终止，
可能只有 CI 状态或首步占位记录。导入收据后移除临时 `push` 规则并更新对应合同，保留手动入口。
[收尾脚本](macos/finalize-macos-eh.py) · [导入模板](import-template.md)

待真机确认的条件包括固定源 commit 和 Homebrew bottle 能否取到、Runner 镜像与 SDK 是否保持兼容，
以及固定 Clang 是否接受两种 exception model。WSL 的 SJLJ 缺符号结果不预设 Darwin 的结果。
runner 排队、构建超时、磁盘不足或上传失败均保留其自身状态。R4 部分关闭，
Windows EH 和已装载插件的跨模块异常传播仍待验证。
[本地合同和门禁](checks/README.md)
