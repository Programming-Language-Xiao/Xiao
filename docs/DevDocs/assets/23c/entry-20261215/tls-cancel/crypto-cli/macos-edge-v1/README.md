# 23C-MACOS-EDGE macOS arm64 真机证据（run 49851999298）

- 工作流：`OLLVM 23 isolated macOS arm64 TLS probe`（[ollvm-macos-tls.yml](../../../../../../../../.github/workflows/ollvm-macos-tls.yml)），run `49851999298` attempt 1，HEAD `9dc8fdfb692839c901a58999987da1e31ccc9fa1`，runner `macos-15` arm64；artifact `ollvm-macos-edge-49851999298-1`。
- 结果：**success / complete=true**（`ci.json` outcomes prepare/build/fixture/probe/verify 全 success，`verification.json`、`probe/summary.json`）。导入后本地 `verify-macos-edge.py --receipt .` 通过。
- 历史：首跑 `49837991733` 为 attempt 3（attempt 1/2 的 job 在无 step 记录时被取消），其 edge 探针成功、仅独立 verify 因 `fixture.rs` 跨平台 CRLF/LF 摘要比较失败；重跑 `49848925281` attempt 1 同样仅在 verify 步骤失败；`0d822c6d`/`9dc8fdfb` 修复为接受 raw/LF/CRLF 归一摘要后，本 run `49851999298` attempt 1 全步骤成功。
- 覆盖：实际 Bun CLI `--allow-crypto` O0 `--obf-seed 1`，plain、`-fla`、`-fla -bcf -sub` 各 5 构建 / 85 运行：
  - 受信叶证书错误 DNS SAN `wrong.xiao.test`（`XIAO_B8_TEST_TLS_HOST` 仅 fixture 子进程环境）：exit 3、`HTTP_TLS_FAILED`、对端握手失败且无 HTTP 请求，plain/FLA/三 pass 逐字一致；
  - 8 类 close/drain 时序（含既有 4 类 + 握手早期关闭、半条 record 关闭、慢速分片期间取消、响应后写半关闭）按 plain 3/FLA 2/三 pass 3 重复；
  - 3 组 4 并发进程/连接（fragmented-drain、slow-cancel、abrupt-close），全回收/对端线程结束/逐字一致；无挂起/超时；
  - 成功正文逐字节 `b"secure"`、缓存 miss→hit、重复 EXE SHA、内嵌 128×/HTTP 组件/归档摘要；未授权 plain 与三 pass `X06-RUNTIME-026` 保旧/无新 IR/无成功缓存（2 次调用）。
- 材料：compiled manifest 与产品 `macos.json` 一致；fixture Runtime/HTTP 同 HEAD 以 `b8-evidence`/`tls-test-support` 隔离重建，新 HTTP/Runtime SHA 与 `macos-v1` 不同、与 Windows/WSL edge fixture 跨平台不可比（`verification.json` 的 `fixture` 段）；>1MiB 归档仅以 `omitted.json` 记字节数与 SHA256（Runtime `548648ba...`、HTTP `9d996800...`）；私钥/临时证书已清理，未入库。
- 未覆盖：混淆 EXE 内部资源/句柄/分配器计数归零（不改 ABI/不加生产后门不可观测，如实 not_run）；>4 并发或更长压力；可选 `-O1`/其它 pass 组合；完整 CLI 全集；R4 关闭与发布/23E 签收不由此宣称。设计与导入见 [macos/README.md](../macos/README.md)，旧 v1 证据 [macos-v1/README.md](../macos-v1/README.md) 未改写。
