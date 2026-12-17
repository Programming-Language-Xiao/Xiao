# 23C-R8-MACOS v2：最终 R8 代码 macOS arm64 实际 CLI 复验（run 50044828607）

- 触发提交：`b29bac96dd5fedb967dc4146dad05196aceb8380`（临时 push 触发，包含 `a105b721`/`2e620d96`/`b3677152`：逐搜索根 macOS SDK 别名、非 macOS 跨根别名恢复、EOF 配额探测等最终 R8 代码），run `50044828607` attempt 1 job 因无可用 runner 被取消（run 结论 failure）；attempt 2 由中枢手动重跑（GitHub 不自动归因），runner `macos-15` arm64。
- 工作流：`OLLVM 23 isolated macOS arm64 TLS probe`；artifact `ollvm-macos-tls-50044828607-2`、`ollvm-macos-edge-50044828607-2`，分别导入 `tls/`、`edge/`。
- 结果：两份 `ci.json` outcomes prepare/build/fixture/probe/verify 全 success、`problems=[]`，`verification.json` complete=true；本地重跑 `verify-macos-tls.py --receipt tls` 与 `verify-macos-edge.py --receipt edge` 均 OK（与 `macos-r8-v1` 相同覆盖：TLS v1 9 构建/55 运行 + edge 5 构建/85 运行、wrong SAN/close-drain/并发/能力）。
- 意义：最终逐根别名代码在 macOS arm64 实际 CLI（SDK inventory 1030 文件与 HTTP/TLS 路径）下成功；34/136 符号链接计数来自早期诊断 run `50018686561`（不是本 v2 artifact 的符号链接普查，v2 identity 不列该普查）。旧 `macos-r8-v1` 为前一版 `d79697f1` 对应证据，保留不改写。
- 临时 push 触发在证据提交中移除（保留 `workflow_dispatch`）；单文件<1MiB、无私钥。
