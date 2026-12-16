# 23C-MACOS-TLS / MACOS-EDGE：macOS 15 arm64 实际 CLI TLS 与 edge 专项工作流

本目录为 macOS arm64（`macos-15` runner）准备独立、轻量的 CI 工作流与探针，
复用 Windows/WSL v6 与 edge-v1 的断言与证据字段，覆盖实际 Bun CLI `--allow-crypto` 的
plain / FLA / BCF / SUB / 三 pass HTTPS 成功、不受信证书、受控取消、close/drain、
受信证书错误 DNS SAN、8 类 close/drain 并发/压力以及未授权能力负例。

**当前状态：v1（run `49816531045` attempt 1，HEAD `f1f12f58`）与 edge（run `49851999298`
attempt 1，HEAD `9dc8fdfb`）均已在 `macos-15` arm64 真机成功运行，结果分别导入
[../macos-v1/README.md](../macos-v1/README.md) 与 [../macos-edge-v1/README.md](../macos-edge-v1/README.md)，
并经 `verify-macos-tls.py` / `verify-macos-edge.py` 本地复核，`complete=true`。edge 首次运行
`49837991733` 的 attempt 1/2 job 被取消（无 step 记录），attempt 3 在独立 verify 步骤因 CRLF/LF
摘要比较失败（探针本身成功）；重跑 `49848925281` attempt 1 同样仅在 verify 失败；`0d822c6d`/`9dc8fdfb`
修复后 `49851999298` attempt 1 全绿（`e2dee4a0` 导入证据并移除临时 push 触发）。v1 首跑
`49813568378` attempt 1 仅 prepare 步骤引用时序失败。**
既有 v5/v6 证据、`macos-v1` 旧记录与 v1 探针/复核脚本未改写；生产 Runtime/ABI/协议/工具清单/
默认权限/registry/128× 策略不变。

**macOS edge（受信错误 SAN、8 类 close/drain 并发/压力）已完成真机取证：run `49851999298`
（attempt 1，HEAD `9dc8fdfb`）成功，结果已导入 [../macos-edge-v1/README.md](../macos-edge-v1/README.md)
并经 `verify-macos-edge.py` 本地复核，`complete=true`。当前 `.github/workflows/ollvm-macos-tls.yml`
仅 `workflow_dispatch`（无 `push` 触发；取证期间临时 `push` 触发已在 `e2dee4a0` 移除，不要重新加）。
由于该 workflow 尚未进入默认分支，当前不能直接 `workflow_dispatch`，需默认分支后或临时触发才能重跑。
（历史：edge 取证前本节曾记录为 `not_run`/待 push 触发；该状态已由上述真机结果取代。）**

## 新增/更新文件

| 文件 | 作用 |
| --- | --- |
| [工作流](../../../../../../../../.github/workflows/ollvm-macos-tls.yml) | `macos-15` 单 job：准备固定 LLVM 23.1.7_1 / lld / 观测插件与 compiled manifest，隔离构建产品 `xiao-core` 与 fixture Runtime/HTTP release 静态库，先跑 v1 再跑 edge 探针与各自独立复核，分别 always 上传 bounded artifact；当前仅 `workflow_dispatch`（无 `push` 触发；取证期间的临时 `push` 触发已在 `e2dee4a0` 移除） |
| [probe-macos-tls.py](probe-macos-tls.py) | v1 探针（未改）：9 次构建、55 次运行（5 变体 × 3 场景 + 4 类 close/drain ×2）与 2 次未授权能力负例 |
| [verify-macos-tls.py](verify-macos-tls.py) | v1 离线独立复核（未改）：摘要、原始日志、内嵌身份、归档/清单摘要、正文逐字节、缓存、EXE SHA、能力负例与 receipt 安全性 |
| [probe-macos-edge.py](probe-macos-edge.py) | 新增 edge 探针：5 次构建、85 次运行（3 变体 × 3 基础场景含 wrong SAN + 8 类 close/drain 重复 + 3 组 4 并发）与 2 次能力负例 |
| [verify-macos-edge.py](verify-macos-edge.py) | 新增 edge 独立复核：摘要/日志/内嵌身份/缓存/正文/错误 SAN/8 类时序/并发/能力负例/fixture 新 SHA 对比与 receipt 安全性 |
| [finalize-macos-tls.py](finalize-macos-tls.py) | always 收集 prepare/fixture 元数据与构建日志，生成 `ci.json`/`index.json`，拒绝或隔离 >1MiB 单文件与私钥材料；新增可选 `--artifact-name` 供 edge artifact 记录正确名称（默认行为不变） |

## 工作流触发与 artifact

- 触发：当前仅 `workflow_dispatch`（无 `push` 触发）。历史取证期间曾临时把
  `codex/23a-ollvm-probe` 加入 `push.branches`，已在导入 edge 证据的 `e2dee4a0` 移除，
  **不要重新加 `push` 触发**。该 workflow 尚未进入默认分支，当前不能直接 dispatch；
  需默认分支后可 `workflow_dispatch`，或另行临时触发。历史触发期间未设置 `paths` 过滤，
  避免漏掉运行期依赖变更。
- 权限 `contents: read`，`concurrency` 按 ref 串行不取消在途；单 job 超时 120 分钟，
  同 job 共享一次 prepare/core/fixture，依次运行 v1 与 edge 探针/复核。
- 两个 artifact 均 `if: always()`、`if-no-files-found: error`、保留 30 天，固定名称：
  - `ollvm-macos-tls-${{ github.run_id }}-${{ github.run_attempt }}`（v1，布局同旧 macos-v1）；
  - `ollvm-macos-edge-${{ github.run_id }}-${{ github.run_attempt }}`（本轮 edge）。
- 各自目录布局（v1 起点 `$RUNNER_TEMP/23c-macos-tls-<run>-<attempt>/receipt`，edge 起点
  `$RUNNER_TEMP/23c-macos-edge-<run>-<attempt>/receipt`）：

  ```text
  ci.json                     运行/平台/工具版本/outcomes/材料摘要/omitted/problems
  index.json                  全部文件的小写相对路径、字节数、SHA256
  omitted.json                仅当有 >1MiB 源文件或安全隔离时出现（不含内容）
  verification.json           verify-macos-tls.py 或 verify-macos-edge.py 的独立复核 JSON
  probe.stdout.log/probe.stderr.log, verify.stdout.log/verify.stderr.log
  probe/
    summary.json              与 windows-v6/linux-v6 或 edge-v1 可比较字段 + platform/capabilities
    https.xiao, tls-peer-config.json, untrusted-public.pem
    https-<variant>[.identity.json, .stdout.log, .stderr.log, -repeat.*]
    https-<variant>-<scenario>[-rN][-<group>-mN].run.stdout.log / .run.stderr.log
    native-tls-denied-*.stdout.log / .stderr.log
  setup/
    prepare.log, host.json, brew-llvm.json, brew-lld.json, source-identity.json,
    linker-identity.json, dependencies.json, dependency-roots.json, tapi-samples.json 等
    compiled-macos-manifest.json, fixture-archives.json, cargo.stderr.log
    tool-versions.txt, core-build.log, bun-install.log, fixture-command.log, core-sha256.txt
  ```


## 工作流步骤与断言

1. **固定工具与清单**：调用 [prepare-macos-product.py](../../../../../23b/entry-20261213/prepare-macos-product.py)
   （`OBF_WORK`/`OBF_RECEIPT` 指向隔离目录），校验 Homebrew LLVM `23.1.7_1`、LLD
   `23.1.7`、bottle/依赖闭包摘要，按固定 commit 物化源码并重建观测插件，生成
   `compiled-macos-manifest.json` 并写入 checkout 的
   `core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json`；工作流随后
   `cmp` 两者。仓库提交的 `macos.json` 模板不改写；CI 生成的清单仅存在于该次 runner，
   经 `setup/compiled-macos-manifest.json` 随 artifact 保存。
2. **产品 core**：`bun install --frozen-lockfile` 后以
   `cargo build --locked --manifest-path core/rust/Cargo.toml --config profile.dev.package.sha2.opt-level=3 -p xiao-driver --bin xiao-core -j 2`
   构建到隔离 `$TLS_TARGET`；日志与 SHA256 写入 receipt。
3. **fixture Runtime/HTTP**：复用 [b8-runtime-archives.py](../../../../../../../../tools/gates/b8-runtime-archives.py)
   `--fixture --target aarch64-apple-darwin --target-dir <隔离 target> --output-dir <新输出>`
   （`XIAO_LLVM_AR`/`XIAO_LLVM_NM` 绑定 `$OBF_SDK` 的 `llvm-ar`/`llvm-nm`，`-j 2`），
   启用 `xiao-runtime-http/b8-evidence` 与 `xiao-runtime/tls-test-support`，得到
   `libxiao_runtime.a` 与 `http/libxiao_runtime_http.a`；`archives.json` 记录 SHA256、
   features、成员数、ABI 归属 19 项等。构建失败即失败，不降级使用生产归档或非 fixture 根。
4. **探针**：[probe-macos-tls.py](probe-macos-tls.py) 显式接收
   `--repo --core --runtime --http --sdk --manifest --work --receipt`，在隔离工作目录/缓存
   以真实 Bun CLI（`cli/ts/src/main.ts`）执行：

   - 源码同 v6 `https.xiao`：调用 `http.request_tls`，打印控制前缀 `0\n0\n1\n1\n`、状态、
     长度与正文字节；O0，`--allow-crypto`，混淆构建带 `--obf-seed 1`。
   - 变体：plain、`-fla`、`-bcf`、`-sub`、`-fla -bcf -sub`；每个混淆变体首次缓存 miss
     并重复构建 hit，重复 EXE SHA 与内嵌身份完全一致。
   - 每变体 3 个基础场景：`tls-success`（TLS1.3 + ALPN `http/1.1`，程序 stdout 末 6 行
     重建正文精确等于 `b"secure"`/hex `736563757265`，对端发送同一正文，close_notify 与
     EOF，stderr 空、exit 0）、`tls-untrusted`（临时自签同名 SAN、有效期覆盖夹具固定墙钟
     2026-12-05 但不受信；握手失败、无 HTTP 请求，`HTTP_TLS_FAILED`/exit 3，stdout 仅控制
     前缀）、`tls-cancel`（对端收到加密请求后写入 native nonce/cancel 文件，
     `X09-DRIVER-001`/exit 2，对端 EOF，进程收割）。
   - 每变体 4 类 close/drain 场景 ×2 次：响应后无 close_notify 断开
     （`HTTP_TLS_FAILED`/exit 3）、响应前截断（`HTTP_TLS_FAILED`/exit 3）、响应前
     close_notify（`HTTP_PROTOCOL`/exit 3）、4 个 TLS 记录分片发送完整响应后优雅关闭
     （exit 0、正文逐字节 `b"secure"`）。五变体 stdout/stderr/exit 逐字一致且重复稳定。
   - 混淆变体断言内嵌 `budget_policy=23c-128x-64MiB-300s-1GiB-v1`、config passes/seed、
     `core_sha256`、`runtime_link_inputs.components` 含 `http`、归档摘要含 fixture
     Runtime/HTTP 真实 SHA、`http_inputs` 条目数与 compiled manifest 的
     `http_link_inputs` 相同且各有 SHA256 字段、各 pass 变换计数 >0、changed 函数数 >0、`-sub`/三 pass 的零候选
     `no_eligible_sites` 记录 ≥1（三 pass flattening 的 `too few blocks`/`too many blocks`
     结构跳过不计入变换）；随后对未授权 `-sub`、`-fla -bcf -sub` 原生 TLS 构建断言
     `X06-RUNTIME-026`/exit 2、旧 EXE 保持、无新 IR、无成功缓存。
   - 探针要求 `darwin/arm64` 且 Python `ssl` 支持 TLS 1.3；在非 macOS 或缺少条件时直接
     以明确错误退出且不创建 receipt（不伪造 macOS 证据）。私钥仅临时写入 `work`，
     结束 `finally` 删除；成功完成后清理临时缓存；接收目录只保留不受信的**公钥证书**。
5. **v1 独立复核**：[verify-macos-tls.py](verify-macos-tls.py) 读取 receipt，独立重算文件
   SHA、逐条核对构建 stdout JSON 与 summary、身份与 compiled manifest（模板不可变字段、
   tools 文件角色/SHA、`target` 为 `aarch64-apple-darwin`）、fixture `archives.json`
   （target/features/ABI/成员/与材料 SHA 一致）、`https.xiao` 源码字节、证书/根 SHA、
   55 条运行与 9 条构建、正文精确 `b"secure"`、错误码/退出码、TLS1.3/ALPN、close/drain
   稳定性、缓存 miss→hit 与重复 EXE SHA、能力负例、receipt 单文件 ≤1MiB 且无私钥标记。
6. **edge 探针**：[probe-macos-edge.py](probe-macos-edge.py) 复用同一 core/fixture/manifest
   与显式路径，在独立 `$EDGE_WORK`/`$EDGE_RECEIPT/probe` 以真实 Bun CLI 执行：
   - 变体：plain、`-fla`、`-fla -bcf -sub`；各混淆变体首次 miss、重复 hit，重复 EXE SHA
     与内嵌身份一致；断言 `budget_policy=23c-128x-64MiB-300s-1GiB-v1`、config passes/seed、
     `core_sha256`、`runtime_link_inputs.components` 含 `http`、归档摘要含 fixture
     Runtime/HTTP SHA、`http_inputs` 数量与 `macos.json` 的 `http_link_inputs` 相同、
     各 pass 变换计数/ changed 函数 >0、`-sub` 零候选 `no_eligible_sites` 记录、三 pass
     flattening 结构跳过不计入变换。
   - 基础场景：`tls-success`、`tls-untrusted`、**`tls-wrong-san`**。wrong SAN 使用受信
     fixture 叶证书（SAN `DNS:server.xiao.test`）与固定根/墙钟，客户端 URL/SNI 为
     `wrong.xiao.test`，仅 fixture 子进程设置 `XIAO_B8_TEST_TLS_HOST=wrong.xiao.test`
     （构建/能力环境显式移除该变量）；断言 exit 3、`HTTP_TLS_FAILED`、stdout 仅控制前缀、
     对端握手失败且无 HTTP 请求（`trusted_leaf_used=true`、`certificate_dns_mismatch=true`、
     无 `request_hex`）、plain/FLA/三 pass stdout/stderr/exit 逐字一致；记录实际错误码、
     材料/根/SAN 与对端 TLS 错误，不改生产证书校验。
   - 8 类 close/drain 场景与 edge-v1 对齐：既有 4 类（响应后 abrupt close、响应前截断、
     响应前 close_notify、4 分片 drain）+ `tls-handshake-early-close`、
     `tls-partial-record-close`（握手+请求后仅发首条加密 record 前半即写半关闭/close）、
     `tls-slow-fragmented-cancel`（首片后写原生 cancel 文件再慢速分片）、
     `tls-half-close-after-response`（完整响应后 TCP 写半关闭无 close_notify）；重复次数
     plain 3 / FLA 2 / 三 pass 3，逐次记录退出码/错误码/耗时，要求无挂起/超时、进程回收、
     对端线程结束、所有变体与重复 stdout/stderr/exit 逐字一致。前三个新时序按差分记录
     实际错误码（不硬编码、不写成产品 timeout）；`tls-slow-fragmented-cancel` 沿用
     `X09-DRIVER-001`/exit 2；`tls-fragmented-drain` 正文逐字节 `b"secure"`。
   - 并发：`concurrent-fragmented-drain`、`concurrent-slow-cancel`、
     `concurrent-abrupt-close` 三组各 4 个独立进程/回环连接（plain、FLA、三 pass、plain）
     经 barrier 同时启动；断言全回收、对端线程结束、无挂起、与单连接基线逐字一致并记录
     各组成员耗时。
   - 能力负例：未授权 plain 与 `-fla -bcf -sub` 原生 TLS 构建均要求 exit 2
     `X06-RUNTIME-026`、旧 EXE 保持、无新 IR、无成功缓存（`--allow-crypto` 不在 argv）。
   - 平台保护/清理：要求 `darwin/arm64` 且 Python `ssl` 支持 TLS 1.3；私钥仅临时写入
     `work` 并在 `finally` 删除，临时缓存/home/暂存目录清理；receipt 仅保留不受信公钥证书；
     不复制任何私钥入库。
7. **edge 独立复核**：[verify-macos-edge.py](verify-macos-edge.py) 读取 edge receipt，独立
   重算文件 SHA、核对摘要/构建 stdout/内嵌身份/compiled manifest 不可变字段与角色、
   fixture `archives.json`（target/features/ABI/成员/SHA）、`https.xiao` 源码、材料/根/SAN、
   `tls-peer-config.json`、5 构建（缓存 miss→hit、重复 EXE SHA、http_inputs、零候选/结构跳过）、
   85 条运行（错误码/退出码/正文精确/8 场景稳定性/3 组并发/进程回收/线程结束/逐字一致）、
   wrong SAN 公开诊断与对端材料、2 次能力负例、receipt 单文件 ≤1MiB 且无私钥标记；
   同时在 `verification.json` 记录新 fixture SHA 相对 `macos-v1` 及 Windows/WSL edge
   fixture 的差异（跨平台 target/toolchain 不同，归档只做同平台对比）。
8. **收尾**：always 运行的 `finalize-macos-tls.py` 对两个 receipt 分别收集已有文件，
   生成 `ci.json`/`index.json`；任何 >1MiB 文件或私钥材料被移出 receipt 至 runner 临时隔离
   目录并记录在 `omitted.json`；setup 日志超限仅省略，probe 证据超限或任何私钥材料会使步骤
   非零退出（artifact 仍上传 bounded 内容）；edge 收尾传入 `--artifact-name` 记录 edge
   artifact 名称。

## 本地复现命令（在 `macos-15` arm64 runner/主机）

以下为可入库文本命令（不依赖被 `.gitignore` 忽略的 `.cmd`）；本地 Windows/WSL 无法运行
macOS 探针，仅可做 `--help`、平台保护与脚本/文档检查：

```bash
# 0) 路径（与 workflow 一致；run id 任取）
root="$RUNNER_TEMP/23c-macos-tls-local"
edge_root="$RUNNER_TEMP/23c-macos-edge-local"
mkdir -p "$root/receipt/setup" "$root/prepare-receipt" "$root/work" "$edge_root/receipt/setup" "$edge_root/work"
export TLS_WORK="$root/work" TLS_TARGET="$root/target" TLS_RECEIPT="$root/receipt"
export EDGE_WORK="$edge_root/work" EDGE_RECEIPT="$edge_root/receipt"
export OBF_WORK="$root/prepare-work" OBF_RECEIPT="$root/prepare-receipt"
export FIXTURE_TARGET="$root/fixture-target" FIXTURE_OUT="$root/fixture"
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0

# 1) 固定 LLVM/插件/manifest（会改写本次 checkout 的 macos.json，勿提交）
python3 docs/DevDocs/assets/23b/entry-20261213/prepare-macos-product.py > "$OBF_RECEIPT/prepare.log" 2>&1
cmp "$OBF_RECEIPT/compiled-macos-manifest.json" core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json

# 2) 产品 core 与 fixture Runtime/HTTP（隔离 target/输出）
bun install --frozen-lockfile > "$TLS_RECEIPT/setup/bun-install.log" 2>&1
CARGO_TARGET_DIR="$TLS_TARGET" cargo build --locked --manifest-path core/rust/Cargo.toml \
  --config profile.dev.package.sha2.opt-level=3 -p xiao-driver --bin xiao-core -j 2 \
  > "$TLS_RECEIPT/setup/core-build.log" 2>&1
XIAO_LLVM_AR="$OBF_SDK/bin/llvm-ar" XIAO_LLVM_NM="$OBF_SDK/bin/llvm-nm" \
  python3 tools/gates/b8-runtime-archives.py --fixture --target aarch64-apple-darwin \
  --target-dir "$FIXTURE_TARGET" --output-dir "$FIXTURE_OUT"

# 3) v1 探针
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/probe-macos-tls.py \
  --repo "$PWD" \
  --core "$TLS_TARGET/debug/xiao-core" \
  --runtime "$FIXTURE_OUT/libxiao_runtime.a" \
  --http "$FIXTURE_OUT/http/libxiao_runtime_http.a" \
  --sdk "$OBF_SDK" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --work "$TLS_WORK" \
  --receipt "$TLS_RECEIPT/probe"

# 4) v1 独立复核（CI 在 finalize 前以显式 manifest/fixture 路径运行）
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-tls.py \
  --receipt "$TLS_RECEIPT" --repo "$PWD" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --fixture-archives "$FIXTURE_OUT/archives.json" \
  --output "$TLS_RECEIPT/verification.json"

# 5) edge 探针（独立 work/receipt）
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/probe-macos-edge.py \
  --repo "$PWD" \
  --core "$TLS_TARGET/debug/xiao-core" \
  --runtime "$FIXTURE_OUT/libxiao_runtime.a" \
  --http "$FIXTURE_OUT/http/libxiao_runtime_http.a" \
  --sdk "$OBF_SDK" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --work "$EDGE_WORK" \
  --receipt "$EDGE_RECEIPT/probe"

# 6) edge 独立复核
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-edge.py \
  --receipt "$EDGE_RECEIPT" --repo "$PWD" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --fixture-archives "$FIXTURE_OUT/archives.json" \
  --output "$EDGE_RECEIPT/verification.json"

# 7) 收尾/索引/安全扫描（失败时也运行；v1 与 edge 各一次）
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/finalize-macos-tls.py \
  --receipt "$TLS_RECEIPT" --repo "$PWD" \
  --prepare-receipt "$OBF_RECEIPT" --fixture-output "$FIXTURE_OUT" \
  --core "$TLS_TARGET/debug/xiao-core"
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/finalize-macos-tls.py \
  --receipt "$EDGE_RECEIPT" --repo "$PWD" \
  --prepare-receipt "$OBF_RECEIPT" --fixture-output "$FIXTURE_OUT" \
  --core "$TLS_TARGET/debug/xiao-core" \
  --artifact-name "ollvm-macos-edge-local"
```

## 证据导入与复核

1. 历史取证流程：当时推送 `codex/23a-ollvm-probe` 触发 workflow（临时 push 触发；导入后由中枢移除，
   当前 workflow 仅 `workflow_dispatch`），下载两个固定名称 artifact：v1 `ollvm-macos-tls-<run_id>-<run_attempt>`、edge
   `ollvm-macos-edge-<run_id>-<run_attempt>`。解压后检查 `index.json`、`ci.json`、
   `omitted.json`（仅允许 >1MiB 的 setup 静态库等记录字节数/SHA256，不得含 probe 证据
   或私钥）、无 `server-key*`/`untrusted-key*`/`*.pk8`/`*.csr` 文件、receipt 单文件
   <1MiB。
2. 若运行成功（`probe/summary.json` 中 `execution_complete=true`、`complete=true`、
   `capabilities_complete=true`、`blocked_variants=[]`，且 `verification.json` 通过）：
   - v1 artifact 如需刷新，保留旧 [../macos-v1/README.md](../macos-v1/README.md) 不改写，
     新结果另存为 `macos-<...>` 历史目录；
   - edge artifact 内容按目录结构导入为
     `docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-edge-v1/`，
     保留 `probe/`、`setup/`、`ci.json`、`verification.json`、`index.json`、`omitted.json`
     与 `probe.stdout.log`/`probe.stderr.log`；同时将
     [../macos-edge-v1/README.md](../macos-edge-v1/README.md) 模板替换为真实结果
     （run/job/attempt/HEAD、runner、构建/运行数、8 场景/并发耗时、新 fixture SHA 与
     `macos-v1`/Windows/WSL 对比、验证结论）。
3. 导入后本地独立复核（Windows/WSL 均可）：

   ```bash
   # v1（旧证据或新目录；默认读取 receipt 内 setup/*）
   python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-tls.py \
     --receipt docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-v1

   # edge（本批新目录）
   python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-edge.py \
     --receipt docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-edge-v1
   ```

   命令默认读取各自 `setup/compiled-macos-manifest.json` 与
   `setup/fixture-archives.json`，并对照仓库 `macos.json` 模板的不可变字段；
   `verify-macos-edge.py` 还会核对 fixture 新 SHA 与 `macos-v1`、Windows/WSL edge
   fixture 的平台差异记录。
4. 更新 [crypto-cli 回执](../README.md) 的 macOS 行/章节，写明 run/job/attempt/HEAD、
   构建与运行数、pass 计数、8 类 close/drain 场景与并发耗时、材料/fixture SHA、
   `ci.json` 记录的工具版本与验证结论；失败或部分运行另存为 `macos-<...>` 历史目录并
   保留真实 `complete=false`/`omitted`，不覆盖旧证据。

## 本地预检（非 macOS 证据）

v1 预检记录见 [checks/local-validation.json](checks/local-validation.json) 与
[checks/py-compile.log](checks/py-compile.log)、[checks/actionlint.log](checks/actionlint.log)、
[checks/workflow-contract.log](checks/workflow-contract.log)、
[checks/docs-gates.log](checks/docs-gates.log)。本轮 edge 本机预检记录见
[checks/edge-local-validation.json](checks/edge-local-validation.json) 与
[checks/edge-py-compile.log](checks/edge-py-compile.log)、
[checks/edge-actionlint.log](checks/edge-actionlint.log)、
[checks/edge-workflow-contract.log](checks/edge-workflow-contract.log)、
[checks/edge-docs-gates.log](checks/edge-docs-gates.log)：Python `py_compile`（v1/edge/finalize）、
actionlint 1.7.7、workflow YAML/路径/artifact 合同、探针 `--help` 与非 macOS 平台保护
（明确失败且不创建 work/receipt）、`check:docs`/`check:usedocs`/`check:layout`，以及
在 `D:/Temp` 用合成 receipt 对 verify-macos-edge/finalize 逻辑做的边界测试（不提交、不冒充
macOS 结果）。这些本地检查不证明 macOS 准备脚本、链接、Python ssl/OpenSSL 或实际 CLI TLS
行为；**macOS edge 真机结论来自后续 CI artifact（run `49851999298`，已导入 `macos-edge-v1` 并经本地
`verify-macos-edge.py` 复核成功），本地预检不替代真机证据**。

## 已知风险与未覆盖

- **历史风险（edge 真机取证前）**：workflow 语法/actionlint、Python 语法与平台保护仅本机
  检查，不证明真实 runner 行为；macOS edge 已由 run `49851999298` 真机补证并导入
  `macos-edge-v1`，v1 真机结果仍以 `macos-v1` 为准。后续若镜像/工具链变化，仍应重新取真机证据。
- **Homebrew/LLVM 与 runner 镜像**：prepare 脚本逐项断言 LLVM `23.1.7_1`、LLD
  `23.1.7`、bottle SHA、formula 闭包与 source patch/树身份；若 GitHub 更新 `macos-15`
  镜像或 bottle 漂移会快速失败并保留 `prepare.log`/`brew-*.json`。
- **runner 容量/时间**：同 job 共享一次 prepare/core/fixture 后依次跑 v1（9 构建/55 运行）
  与 edge（5 构建/85 运行 + 3 组 4 并发），brew 安装与 CMake 观测插件 `-j 2` 较慢；
  job 超时 120 分钟，单次 CLI 构建 380 秒、单次运行 15 秒；若 runner 排队/超时或并发
  进程在慢速 2 核 runner 上抖动，任何超时/非预期错误直接失败并保存 partial receipt
  （不伪造成成功）。两次 finalize 各自隔离 quarantine，artifact 分别上传。
- **Python ssl 与 OpenSSL CLI**：工作流在准备步骤前要求 `python3` 的 `ssl.HAS_TLSv1_3`
  并记录 OpenSSL 版本；探针用 `openssl pkey` 转换 B7 PKCS#8 私钥、`openssl ca -selfsign`
  生成覆盖固定墙钟的不受信同名证书。edge 还使用 `ssl.MemoryBIO`/`wrap_bio` 发送半条
  TLS record、直接 `shutdown(SHUT_WR)` 写半关闭、以及 TLS 1.3 下对端握手期 alert/EOF，
  平台 OpenSSL 版本可能改变对端 `tls_error` 文本或告警顺序（因此 `peer_error_identical`
  等只如实记录、不硬编码），新时序错误码按差分/实际值校验；若 macOS runner 的
  LibreSSL/OpenSSL 选项不兼容，探针会失败并保存 `openssl-*.stdout/stderr.log`，
  需要另行适配后再真机重跑。
- **fixture 路径大小写**：探针引用 B7 fixtures 与仓库源文件均按已提交大小写；macOS
  APFS 默认大小写不敏感，若克隆/工作区路径大小写漂移，`include_bytes!` 或 fixture 读取
  会失败并显式报错，不会改用生产根。
- **夹具身份与生产边界**：所有成功身份绑定本次独立构建的 fixture HTTP/Runtime SHA，
  features 为 `b8-evidence`/`tls-test-support`；本轮 fixture 会重建以包含
  `XIAO_B8_TEST_TLS_HOST` 仅测试别名，新 SHA 记录在 `verification.json` 的 `fixture`
  段并与 `macos-v1`、Windows/WSL edge fixture 做平台差异记录；不发布该归档、不写成生产
  信任根或默认权限扩展。核心为同 HEAD 隔离构建，128× 策略与清单模板不变。
- **环境变量作用域**：`XIAO_B8_TEST_TLS_HOST=wrong.xiao.test` 仅在 `tls-wrong-san` 的
  fixture 子进程 `env` 中设置，探针从构建/能力环境显式移除 `XIAO_B8_*` 与运行控制变量；
  非 fixture 构建不读取该变量。
- **未覆盖**：混淆运行内部句柄/分配器/pool/响应计数归零、更多并发规模（>4 进程/连接）
  或更长时延/多次运行压力、其它 pass 组合（如 `-O1`）、完整 CLI 测试全集与发布签收；
  本批不据此关闭 R4 或宣称 TLS 全范围覆盖。旧 v3–v6/macos-v1 证据与 v1 探针源码未改写。
