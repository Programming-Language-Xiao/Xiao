# macOS 128× 预算真机证据：run 49457157655

- HEAD：`59a7699e`（128× 批准落地 `2b1408ac`、探针适配 `f2da4433`、workflow 串行化 `59a7699e`）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch；`macos-arm64` 与 `product-arm64` 两个 job 均 **success**
- `verdict.json`：`product_complete=true`、`real_opt_faults_complete=true`、`http_complete=true`、`http_required=true`、`semantics_complete=true`、`semantics_required=true`、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`

## 实际结果

- `product.json`：107 条实际 CLI 记录、`complete=true`（新 128× 策略下原 budget 用例 `control-O0-bcf-fla` 合法成功并重复命中；其余矩阵无回归）。
- `http.json`：6 条记录、`complete=true`（HTTP 归档变体 miss/hit/恢复，输出一致，身份含 HTTP 归档与 `libresolv.tbd`）。
- `macos-semantics.json`：56 条记录、`complete=true`（32 首次 + 24 成功项 repeat）：
  - 52 条 success；4 条 `X11-CLI-OBF-008`（control 含 SUB 的零生效，预期拒绝）。
  - **三 pass `-fla -bcf -sub` 在 macOS 实际成功**：`sub-iterator` 计数 SUB/BCF/FLA = 1/31/1，`arithmetic-iterator` = 1/63/2，`condition-no-else` = 1/17/1；均 `semantic_equal=true`，repeat `cache_hit=true` 且 EXE SHA 相同，内嵌身份预算策略为 `23c-128x-64MiB-300s-1GiB-v1`。
  - 内嵌身份与新预算策略一致；三 pass 放大在 macOS 上也落在 128× 内（具体 IR 大小见 `macos-semantics/` 下记录日志）。

## 边界

- 本批语义语料为 O0 × 8 pass 子集，不含 O1–O3 三 pass 全矩阵、macOS 性能五次冷构建/RSS 测量、对抗/深 CFG 语料、TLS/证书/取消/drain/close 资源归零、精确 kill/断电、RTTI/EH/ABI 全类别。
- 阈值批准仅限固定候选受信本地（`threshold-approval.json`）；独立复审、来源/签名与最终签收未完成，`release_ready=false`。
- workflow 将 product-arm64 设为 `needs: macos-arm64`（`if: always()`）以串行申请容量紧张的 macOS runner；不改变任何断言。
