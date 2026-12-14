# macOS 产品探针：run 49233884665

- HEAD：`9dfe8a677a90dae4c588245407e170173be9565c`（R6–R10 整改 + Darwin `-lto_library` 剥离）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch
- 结果：`macos-arm64`、`product-arm64` 两个 job 均 success
- 结论：`verdict.json` = `product_complete=true`、`real_opt_faults_complete=true`、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`

## 实际 CLI 矩阵

`product.json` 共 107 条真实 `xiao build` 记录，`complete=true`：

- 44 条 exit 0（普通基线 + BCF/FLA 成功样本）；
- 49 条 `X11-CLI-OBF-008`（SUB 零生效拒绝，与既有观测行为一致）；
- 10 条 `X11-CLI-OBF-007`（预算拒绝）；
- 2 条 `X11-CLI-OBF-009`（R1 辅助 IR 预检拒绝）；
- 各 1 条 `X11-CLI-OBF-002`（缺插件）与 `X11-CLI-OBF-003`（坏插件）。

成功样本覆盖 `control`/`denied` 的 BCF、FLA 在 O0–O3，以及 `error` 的 BCF、FLA、BCF+FLA 在 O1–O3；每项均断言运行 stdout/stderr/exit 与普通基线一致、内嵌身份读回。`seed-repeat` 与 `source-restored` 为 cache hit；`seed-2`、`seed-18446744073709551615`、`source-change` 为 miss 且 EXE 不同。缺/坏插件、零生效、预算拒绝均保持旧 EXE、无新 IR、无成功缓存。

## 链接与工具

- `startup-object-probe.json`：SDK `usr/lib/crt1.o` 实际存在（SHA256 记录），作为 `link_inputs_before`；`crti.o`/`crtn.o` 不存在，保持空。
- `darwin-link-plan.stderr.log`：Homebrew clang 23.1.7 的 Darwin `-###` 原始计划，包含 `-lto_library` 提示；产品只剥离该提示，其余裸 `-l`/框架/响应文件仍拒绝。
- `compiled-macos-manifest.json`：`link_directories=[<SDK>/usr/lib]`、`link_inputs_before=[crt1.o]`，与编译进核心的清单一致。
- `resource-tests.log`：30 passed、0 failed、2 ignored（父测试启动的子进程 fixture）。
- `real-opt-faults.json`：固定 opt 的注册失败、崩溃、非法 IR、缺插件四类真实进程故障完成；与产品接纳矩阵分开。

## 边界

本目录只证明该 HEAD 的 macOS 实际 CLI 产品探针通过，不证明全物料 cache miss/hit 矩阵、配套身份接纳后的完整故障插件端到端、TAPI install-name 所指系统 dylib 字节闭包、并发/中断/断电、来源/签名或 23C 性能。独立复审仍为 pending；`release_authorized=false`。历史 run `49156803838`、失败 run `49229234999` 不作为本 run 的通过依据。
