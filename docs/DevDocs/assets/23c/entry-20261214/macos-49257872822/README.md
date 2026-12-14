# macOS 探针：23C-0 修订 run 49257872822

- HEAD：`ffeaa0df`（TAPI v4 多文档、带点 targets、嵌套字段忽略；R8 单次读取/文本上限）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch
- 结果：`product-arm64`、`macos-arm64` 两个 job 均 success
- `verdict.json`：`product_complete=true`、`real_opt_faults_complete=true`、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`

## 实际 CLI 矩阵

`product.json` 共 107 条真实 `xiao build` 记录、`complete=true`：

- 44 条 exit 0；其中 32 条为混淆成功（BCF/FLA 多级、error 样本 BCF+FLA），其余为普通基线；
- 49 条 OBF-008（SUB 零生效拒绝）、10 条 OBF-007（预算拒绝）、2 条 OBF-009（R1 拒绝）、各 1 条 OBF-002/003（缺/坏插件）。

成功行均断言 stdout/stderr/exit 与 plain 基线一致、内嵌身份读回；`seed-repeat`/`source-restored` cache hit，`seed-2`/`seed-max`/`source-change` miss 且 EXE 不同；拒绝行保持旧 EXE、无新 IR、无成功缓存。

## TAPI 与资源

- `tapi-samples.json`：`libSystem/libc/libm.tbd` 为同一 327843 字节文件，含 **39 个列 0 `--- !tapi-tbd` 文档**；`libresolv.tbd`/`libc++.tbd` 为单文档。多文档逐篇通过 version/targets/install-name 校验，嵌套缩进字段被忽略。
- `rustc-native-static-libs.log`：实际 `-lSystem -lc -lm`。
- `resource-tests.log`：36 passed/0 failed/3 ignored（父测试启动的子进程 fixture 与固定 SDK 复现）。
- `startup-object-probe.json`: SDK `usr/lib/crt1.o` 存在并进入 `link_inputs_before`；`crti.o`/`crtn.o` 不存在。
- `darwin-link-plan.stderr.log`：Darwin 默认计划，`-lto_library` 提示已按规则剥离。

## 边界

本目录证明 23C-0 修订在 macOS 的真实 CLI 探针通过；仍不证明完整 TAPI/YAML 语义（exports/reexports 未解释）、install-name 系统 dylib 字节闭包、全物料 cache/fault 矩阵、语义矩阵、正式性能阈值、来源/签名或发布签收。`release_ready=false`；23C-1（R4）尚待执行。历史失败 run（49241651704/49245427938/49251000154）保留为迭代证据，不作为本 run 的通过依据。
