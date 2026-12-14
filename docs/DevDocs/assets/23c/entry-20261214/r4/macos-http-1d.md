# 23C-1D macOS HTTP 混淆验证入口

中枢将本分支 commit/push 后，手动 dispatch `.github/workflows/ollvm-probe.yml` 的 `product-arm64` job。当前本地 Windows/WSL 不能执行 Apple ARM64 链接；本文件及本地合同测试不是 macOS 运行证据。

该 job 在 release 中依次构建 `xiao-runtime` 和 `xiao-runtime-http`，HTTP 静态归档预期为 `libxiao_runtime_http.a`。现有实际 CLI 矩阵之后，新增独立 HTTP 步骤，使用同一 `$OBF_SDK`、生成的 macOS manifest、当前 checkout 的 core、两个 Runtime 归档，以及隔离的 `$OBF_WORK/http` 和缓存。原产品矩阵不改。报告写入 `$OBF_RECEIPT/http.json`，逐次 CLI/运行日志、链接器工具日志和身份写入 `$OBF_RECEIPT/http/`；归档/对象工具输出另存顶层日志。

探针在本机离线编译并运行真实 Xiao CLI 语料：`std.http` 客户端请求 loopback `127.0.0.1:1`，要求 plain 以 `HTTP_TIMEOUT`、exit 3 结束，同时 stdout 为 `0\n0\n1\n1\n`。混淆 base 首构建必须 miss、重复必须 hit；归档加入未用对象后必须 miss、重复 hit；恢复 base 必须 hit。五个 HTTP 产物的运行 stdout、stderr、exit 必须与 plain 逐字相同。内嵌身份须含 http runtime component、HTTP 归档摘要，并绑定 macOS 清单的每个 `http_link_inputs`（预期 `SDK/usr/lib/libresolv.tbd`，仅 SDK 文件存在时登记）。缓存目录必须从空状态开始，输出采用无 `.exe` 的独立文件名；失败时探针检查旧输出、无新 IR、无新增成功缓存并保留 partial `http.json`。

探针保留 Windows/Linux 入口：Windows 输出仍带 `.exe`；Unix 输出不带扩展名。macOS 要是返回 `HTTP_CONNECT_FAILED`、TAPI 拒绝、额外系统符号未解析、链接/加载错误或摘要不一致，job 应失败并上传现场。不可通过改错误码/运行输出断言、略过失败步骤或补写成功摘要来验收；根据回执独立评估系统库/API 差异，产品范围外不现场改码。

finalize-probe.py 的可选 `--require-http` 只在此 product-arm64 job 启用，另记 `http_complete` 与 `http_required`。旧字段 `product_complete`、`real_opt_faults_complete` 继续只表示各自原摘要 complete；新 HTTP 不能替代任一既有门槛，三者均满足才使 `all_required_probes_complete=true`，仍不赋予 release readiness。无 HTTP 参数的历史调用保留旧完整性判定，旧 23C-0/1B 摘要没有被改写或提升为 HTTP 通过。

本地已运行 actionlint、PyYAML workflow 合同解析、HTTP/verdict 探针 Python 编译及 6 个临时 verdict fixture（包括缺失/不完整 HTTP 拒绝和不覆盖旧门槛）。完整日志/fixture 位于 `macos-http-1d-checks/`。这些检查没有构建 macOS 工具链，也不证明 loopback 行为或 `libresolv.tbd` 在 Apple runner 上成功。待 dispatch 的 artifact 才能提供首次 macOS HTTP CLI、链接身份和缓存闭环证据。
