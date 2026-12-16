# 23C-MACOS-EDGE macOS arm64 真机证据（待导入）

本目录为 `macos-15` arm64 上 23C-MACOS-EDGE（受信证书错误 DNS SAN、8 类 close/drain
时序与并发/压力、能力负例）的证据导入模板。**当前尚未在 macOS 真机运行，状态
`not_run`**；在 `.github/workflows/ollvm-macos-tls.yml` 于 `codex/23a-ollvm-probe`
分支触发并成功后，由中枢下载 artifact 导入本目录，再把以下字段替换为真实记录。

- 工作流：`OLLVM 23 isolated macOS arm64 TLS probe`（[ollvm-macos-tls.yml](../../../../../../../../.github/workflows/ollvm-macos-tls.yml)）。
- 触发方式：临时 `push` 分支 `codex/23a-ollvm-probe`（中枢推送触发；导入移除该触发由中枢处理）。
- artifact：`ollvm-macos-edge-<run_id>-<run_attempt>`（固定名称，`if: always()` 上传，
  保留 30 天）；同 job 另上传既有 v1 artifact `ollvm-macos-tls-<run_id>-<run_attempt>`。
- 待填：run id / attempt / HEAD / runner 镜像 / `ci.json` outcomes / probe stdout /
  `verification.json` / `probe/summary.json`。
- 预期覆盖：实际 Bun CLI `--allow-crypto` O0 `--obf-seed 1`，plain、`-fla`、
  `-fla -bcf -sub` 各 5 构建 / 85 运行（3 基础场景 + 8 类 close/drain × 重复 + 3 组 4 并发）
  + 2 次能力负例；受信叶证书错误 SAN `wrong.xiao.test`（`XIAO_B8_TEST_TLS_HOST` 仅 fixture
  子进程）`HTTP_TLS_FAILED`/exit 3、对端握手失败且无 HTTP 请求；正文逐字节 `b"secure"`；
  缓存/身份/128×/HTTP 组件/归档摘要；`X06-RUNTIME-026` 保旧/无新 IR/无成功缓存。
- 预期材料：compiled manifest 与产品 [macos.json](../../../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json)
  一致；fixture Runtime/HTTP 由同 HEAD 的 `b8-evidence`/`tls-test-support` 隔离重建，
  新 SHA 与旧 `macos-v1` 及 Windows/WSL edge fixture 差异记录在 `verification.json` 的
  `fixture` 段；>1MiB 归档仅以 `omitted.json` 记录字节数与 SHA256，无私钥入库。
- 导入后本地复核（默认读取 `setup/compiled-macos-manifest.json` 与
  `setup/fixture-archives.json`）：

  ```bash
  python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-edge.py \
    --receipt docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-edge-v1
  ```

- 设计与导入步骤见 [macos/README.md](../macos/README.md)，旧 v1 证据见
  [macos-v1/README.md](../macos-v1/README.md)（保留不改写），脚本见
  [probe-macos-edge.py](../macos/probe-macos-edge.py) 与
  [verify-macos-edge.py](../macos/verify-macos-edge.py)。
- 未覆盖：混淆 EXE 内部资源计数归零（无生产后门/ABI 修改不可观测，如实 not_run）；
  更多并发规模（>4 进程/连接）或更长时延/多次运行压力；可选 `-O1` 与其它 pass 组合；
  完整 CLI 测试全集与发布签收；本证据不声称 R4 关闭或 23E 可发布。
