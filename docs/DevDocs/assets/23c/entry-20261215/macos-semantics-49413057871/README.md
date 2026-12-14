# macOS 新语义语料证据：run 49413057871

- HEAD：`756ec677`（23C-2B-1 macOS 语义探针步骤）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch；`product-arm64` job **success**；`macos-arm64` 首次因 runner 容量被取消，单独重跑后 **success**，run 最终结论 success。
- `verdict.json`（product artifact）：`product_complete=true`、`real_opt_faults_complete=true`、`http_complete=true`、`http_required=true`、`semantics_complete=true`、`semantics_required=true`、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`。

## 实际结果

`macos-semantics.json` 共 49 条实际 CLI 记录、`complete=true`：

- 38 条 success（含 17 条成功项 repeat，cache hit、EXE SHA 相同）；运行 stdout/stderr/exit 与 plain 逐字一致，内嵌身份计数显示所选 pass 实际生效。
- **SUB 在 macOS 生效**：`sub-iterator` 的 `-sub`、`-bcf -sub`、`-fla -sub` 均成功且 SUB 计数符合预期（此前旧语料 SUB 零生效是样本结构限制，不是 macOS pass 禁用）。
- 4 条 OBF-008（零生效拒绝，含 control 的 sub/三 pass 组合），7 条 OBF-007（三 pass 的 `sub-bcf-fla` 在 sub-iterator/arithmetic-iterator/condition-no-else 上均 `ir-growth-or-size`）；均保留旧 EXE、无新正式 IR、无成功缓存。三 pass 在当前 50× 限额下未成功，符合 23C-3A 预期，阈值未放宽。
- 同 run 的 `product.json`（107 条）与 `http.json`（6 条）均 `complete=true`，说明新语义步骤不破坏既有矩阵与 HTTP 闭环。

## 边界

- 本批语义语料为 O0 × 8 pass 子集（4 语料 + repeat），不含 O1–O3 完整组合、macOS 完整 160 格、TLS/证书/取消/drain/close 资源归零、macOS 性能 RSS 测量。
- 三 pass 的正式阈值仍为未批准草案（`threshold-proposal.json`），实现者未自行放宽。
- macos-arm64 基础探针已单独补跑成功；本目录的 product job 成功是独立可核对的产品证据。R4/R5、来源/签名与发布签收仍未完成。
