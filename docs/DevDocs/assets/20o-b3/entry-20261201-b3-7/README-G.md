# 20O-B3-7G-FINAL 资源与载体链接补证

六模块三平台性能复算为 **612 组、3,060 批通过，缺 0 批**。本批改动留在工作区。两项采集入口已接入维护回归，含本批改动的 CI 待中枢运行。六项登记的实际差分为 `[]`，均为 `planned`。`b3_internal_closeout_ready=false`，B4 交接继续使用受限快照。[三平台性能](performance.json) · [收口矩阵](closeout.json) · [登记评审和回滚](registry-review.json) · [B4 交接](b4-handoff.json)

## macOS 资源专测

在维护回归原生 macOS 作业运行 Runtime 普通单测和驱动的五个实际目标 `20o_b3_time_tutorial`、`20o_b3_args_cli`、`20o_b3_fs_tutorial`、`20o_b3_env`、`20o_b3_log_vm`。`args` 和 `cli` 共用的原生专项用 B3-1 的 macOS 生成器 23 原件单独执行。每组保存原始 stdout、stderr、命令、退出码和逐例计数。每个共用必测项须在对应目标出现 `ok`。归档名为 `b3-7g-resources-macOS-<run>-<attempt>`。[采集脚本](../../../../../tools/gates/b3-resource-tests.py) · [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

| 模块 | 已有 macOS CI 通过／共用必测 | 待补 |
| --- | ---: | ---: |
| `time` | 4／6 | 2 |
| `args` | 5／9 | 4 |
| `cli` | 0／4 | 4 |
| `fs` | 6／7 | 1 |
| `env` | 11／15 | 4 |
| `log` | 10／13 | 3 |

两项平台专用 `fs` 用例在 macOS 归档中以 `ignored` 列示。`fs_windows_long_paths_allow_atomic_no_replace` 使用 Windows 长路径与目录项提交接口，`fs_rename_refuses_cross_volume_copy` 使用 Linux 的 `/dev/shm` 作为第二文件系统。两项各自由原平台原件签核。其余缺项保留逐例名称和历史作业身份。[逐例矩阵](closeout.json) · [Windows、Linux 原件索引](resources.json)

## Windows 载体

C 批入口根的 `windows-native.zip` 保存教程 Clang 追踪，`logs/c/windows-carrier-native.zip` 保存载体原件和 28 条链接命令。对比维护回归 `46557998115/1` 的 Windows 作业 `142337831826`、产物 `15445164750`，旧 CI 包的 28 件 PE 均有同次 map 和 `Complete`，链接命令为 0 条。Rust 工具链入口收集 Clang 的 stderr，Clang 追踪由 `CC_PRINT_OPTIONS` 和 `CC_PRINT_OPTIONS_FILE` 单独输出。本机 C 批设置了这两个变量，旧 CI 步骤未设置。[C 批原件清单](archive-large-files.json) · [原 CI 产物信息](logs/g/carrier-ci-artifact.json)

修法是在产物所在目录保存 `clang.log`，在 Git Bash 内前置 MSVC、将传给 Windows 工具的路径转换成原生绝对路径，然后对照原始追踪、PE、LLVM、Runtime 和同次 map 生成 `carrier-links.json`。链接命令须逐件唯一，PE、LLVM 和 map 的 SHA-256 须与产品回执一致。采集与打包分步执行，按运行和尝试号归档，失败也保留输出。

本机使用 Git for Windows Bash、MSVC、Rust 1.96.0 和 MSYS2 UCRT64 LLVM 复跑工作流的载体及打包步骤。载体入口 1 通过、0 失败、0 忽略。六模块双导入 O0/O3 共 24 件，混合样本两份 Runtime 各两档共 4 件，合计 **28/28 同时具有链接命令和 COFF `Complete`**。本机原包与旧 CI 包的摘要见清单，逐件索引和原始追踪已封存。[载体审计脚本](../../../../../tools/gates/b3-carrier-links.py) · [原件清单](logs/g/carrier-archives.json) · [本机复验](logs/g/carrier-replay.zip)

## 审计和重试

在仓库根用 `audit-d.py` 分别运行 `--build`、`--self-test` 和 `--verify`。`--performance-root` 指向 F 批的三平台性能原件根，`--carrier-root` 指向清单内两份 Windows 原包所在目录。大包按既有策略保留在本机证据目录。两项新反例分别核对无 macOS 作业时的通过声明，以及把本机链接记录算入 CI 的声明。[复算脚本](audit-d.py) · [自反例](self-negative-result.json)

工作区测试 1,863 通过、0 失败、70 忽略。Clippy、fmt、docs、layout、coverage、UseDocs、`git diff --check` 和 actionlint 均退出 0。覆盖率 12,717／14,129（90.01%），公共 API 6,289／6,289（100%）。覆盖率首跑等待并发 Cargo 锁超时，串行重跑通过。[门禁记录](doc-gates.json)

- Windows 本机首次选中 Git 的 `link.exe`，Cargo 退出 101。本机首轮的打包脚本提取也越过 YAML 段尾，退出 127。修正 Bash 的 `PATH` 和本机复跑脚本的段落匹配后，载体和打包均退出 0。[首败和复跑](logs/g/carrier-replay.zip)
- 本批误触发了旧提交的 Windows CI 重跑。第 2 次尝试检查的仍是 `8325bf2b`，已取消。第 1 次尝试的作业和产物仍按实际身份引用。待中枢运行包含当前改动的新候选，并读取 macOS 资源包及 Windows 载体包后复判登记。[原 Windows 作业](logs/g/carrier-ci-job.json) · [取消记录](logs/g/old-rerun.json)
- 审计首跑在导出 B4 TOML 时遇到路径键格式错误。改用带路径字段的列表后重算，首跑和后续审计退出码保存于 `logs/g/audit.zip`。A/C/F 的原重试证据按原身份保留。[F 批回执](README-F.md)
