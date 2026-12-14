# macOS HTTP 混淆产品证据：run 49368495594

- HEAD：`b06b46e0`（23C-1C `http_link_inputs` 修复 + workflow `--timeout-server`）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch；`product-arm64`、`macos-arm64` 两个 job 均 success
- `verdict.json`：`product_complete=true`、`real_opt_faults_complete=true`、`http_complete=true`、`http_required=true`、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`

## 实际结果

- `product.json`：107 条实际 CLI 记录、`complete=true`（既有非 HTTP 矩阵在 `http_link_inputs` 改动后无回归）。
- `http.json`：6 条实际 CLI 记录、`complete=true`：
  - `plain` 成功运行（exit 3，`HTTP_TIMEOUT`）；
  - `base` 混淆成功（miss）→ `base-repeat` hit；
  - `http-variant`（HTTP 归档加入未使用对象）成功（miss）→ `http-repeat` hit；
  - `restored` 恢复原归档/核心 hit；运行输出/错误/exit 与 plain 逐字一致。
  - 内嵌身份包含 HTTP 组件、HTTP 归档内容摘要与 `http_inputs`（macOS `libresolv.tbd`）摘要。
- `prepare` 生成的清单 `link_directories`/`http_link_inputs` 与 `compiled-macos-manifest.json` 一致；真实 SDK 多文档 TAPI v4 仍通过。

## 网络与边界

- HTTP 语料使用 runner 本地回环监听器（接受连接但不响应），触发稳定的 `HTTP_TIMEOUT`，无公网依赖；未验证 TLS、取消/drain、连接成功响应与证书失败（23C-2B 范围）。
- HTTP 探针只验证 O0/FLA 的 archive 身份/缓存闭环，不等于 HTTP 全 O 级/全 pass 组合矩阵。
- 本目录证明该 HEAD 的 macOS 实际 CLI HTTP 链接与运行闭环；R4 仍未关闭（完整 RTTI/EH、ABI、精确 kill/断电、全物料/全 pass 矩阵、macOS 1B 等），来源/签名与发布签收未完成。独立复审 pending，`release_ready=false`。
