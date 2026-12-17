# 23C-R8-MACOS：macOS arm64 实际 CLI 复验（run 50019163439）

- 工作流：`OLLVM 23 isolated macOS arm64 TLS probe`，run `50019163439` attempt 1，HEAD `d79697f1aa3a0c62c982fa079119ba28d4103050`，runner `macos-15` arm64；artifact `ollvm-macos-tls-50019163439-1` 与 `ollvm-macos-edge-50019163439-1`（分别导入 `tls/`、`edge/`）。
- 原因：R8 边界代码首次真机运行 `50015478817`（`d5b86419`）在 v1/edge 探针均报 `X11-CLI-OBF-003/link-input-outside-manifest-roots`。临时诊断发现 macOS SDK `usr/lib` 有 136 个符号链接、其中 34 个文件符号链接（`libblas.tbd`/`libtcl.tbd`/`libkrb5.tbd` 等）指向同一 `MacOSX.sdk` 根下的 `System/Library/Frameworks/...`；`d79697f1` 使 macOS `SearchRoots::contains` 同时允许搜索根所属 `.sdk` 根内的规范目标（不扩大到 `.sdk` 外）。
- 结果：本 run `ci.json` outcomes prepare/build/fixture/probe/verify 全 success、`verification.json` complete=true；本地重跑 `verify-macos-tls.py --receipt tls` 与 `verify-macos-edge.py --receipt edge` 均 OK（v1：9 构建/55 运行五变体+能力；edge：5 构建/85 运行 wrong SAN/8 类 close-drain+并发+能力）。
- 覆盖意义：证明 R8 新资源边界在 macOS arm64 实际 CLI（含 macOS SDK 库存、TLS/HTTP 路径）下正常工作；macOS `.sdk` 符号链接边界规则由真机证据验证。
- 说明：临时 push 触发已在证据提交中移除（workflow 仅 `workflow_dispatch`）；`d79697f1` 的 maintenance run `50019163554` 初跑 macOS B8 回归失败（B8 服务端 socket 缓冲超过 512KiB 断言，原因待查的间歇性失败；首轮 macOS job 早于 TLS job 启动，已保留日志；重跑 attempt 2 六作业全部通过）；本目录原始 artifact 单文件<1MiB、无私钥；旧 `r8-bounds` 证据未改。
