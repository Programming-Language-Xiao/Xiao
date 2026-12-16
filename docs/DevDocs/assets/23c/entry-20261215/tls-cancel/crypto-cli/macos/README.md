# 23C-MACOS-TLS：macOS 15 arm64 实际 CLI TLS 专项工作流

本目录为 macOS arm64（`macos-15` runner）准备独立、轻量的 CI 工作流与探针，
复用 Windows/WSL v6 的断言与证据字段，覆盖实际 Bun CLI `--allow-crypto` 的
plain / FLA / BCF / SUB / 三 pass HTTPS 成功、不受信证书、受控取消、close/drain
以及未授权能力负例。

**当前状态：已在 `macos-15` arm64 真机成功运行（run `49816531045`，HEAD `f1f12f58`，
artifact `ollvm-macos-tls-49816531045-1`），结果导入 [../macos-v1/README.md](../macos-v1/README.md)
并经 `verify-macos-tls.py` 本地复核，complete=true；首跑 `49813568378` 仅工作流 prepare 步骤
引用时序失败。** 既有 v5/v6 证据与探针未改写；生产 Runtime/ABI/协议/工具清单/默认权限/
registry/128× 策略不变。

## 新增文件

| 文件 | 作用 |
| --- | --- |
| [工作流](../../../../../../../../.github/workflows/ollvm-macos-tls.yml) | `macos-15` 单 job：准备固定 LLVM 23.1.7_1 / lld / 观测插件与 compiled manifest，隔离构建产品 `xiao-core` 与 fixture Runtime/HTTP release 静态库，运行探针与独立复核，always 上传 bounded artifact |
| [probe-macos-tls.py](probe-macos-tls.py) | 适配 v6 的实际 CLI 探针：9 次构建、55 次运行（5 变体 × 3 场景 + 4 类 close/drain ×2）与 2 次未授权能力负例 |
| [verify-macos-tls.py](verify-macos-tls.py) | 离线独立复核摘要、原始日志、内嵌身份、归档/清单摘要、正文逐字节、缓存、EXE SHA、能力负例与 receipt 安全性 |
| [finalize-macos-tls.py](finalize-macos-tls.py) | always 收集 prepare/fixture 元数据与构建日志，生成 `ci.json`/`index.json`，拒绝或隔离 >1MiB 单文件与私钥材料 |

## 工作流触发与 artifact

- 触发：`push` 到 `codex/23a-ollvm-probe` 分支（新 workflow 尚未进入默认分支，
  因此当前以中枢推送本分支触发；同时保留 `workflow_dispatch` 入口，分支推送后
  在默认分支可见或由中枢 API 触发时可用）。未设置 `paths` 过滤，避免漏掉运行期
  依赖变更；该分支上的推送都会运行。
- 权限 `contents: read`，`concurrency` 按 ref 串行不取消在途；job 超时 120 分钟。
- artifact 名称固定：`ollvm-macos-tls-${{ github.run_id }}-${{ github.run_attempt }}`，
  `if: always()`，`if-no-files-found: error`，保留 30 天。
- artifact 目录布局（`$TLS_RECEIPT`，起点为 `$RUNNER_TEMP/23c-macos-tls-<run>-<attempt>/receipt`）：

  ```text
  ci.json                     运行/平台/工具版本/outcomes/材料摘要/omitted/problems
  index.json                  全部文件的小写相对路径、字节数、SHA256
  omitted.json                仅当有 >1MiB 源文件或安全隔离时出现（不含内容）
  verification.json           verify-macos-tls.py 的独立复核 JSON
  probe.stdout.log/probe.stderr.log, verify.stdout.log/verify.stderr.log
  probe/
    summary.json              与 windows-v6/linux-v6 可比较字段 + platform/capabilities
    https.xiao, tls-peer-config.json, untrusted-public.pem
    https-<variant>[.identity.json, .stdout.log, .stderr.log, -repeat.*]
    https-<variant>-<scenario>[-rN].run.stdout.log / .run.stderr.log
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
5. **独立复核**：[verify-macos-tls.py](verify-macos-tls.py) 读取 receipt，独立重算文件
   SHA、逐条核对构建 stdout JSON 与 summary、身份与 compiled manifest（模板不可变字段、
   tools 文件角色/SHA、`target` 为 `aarch64-apple-darwin`）、fixture `archives.json`
   （target/features/ABI/成员/与材料 SHA 一致）、`https.xiao` 源码字节、证书/根 SHA、
   55 条运行与 9 条构建、正文精确 `b"secure"`、错误码/退出码、TLS1.3/ALPN、close/drain
   稳定性、缓存 miss→hit 与重复 EXE SHA、能力负例、receipt 单文件 ≤1MiB 且无私钥标记。
6. **收尾**：always 运行的 `finalize-macos-tls.py` 在有失败时仍收集已有文件，生成
   `ci.json`/`index.json`；任何 >1MiB 文件或私钥材料被移出 receipt 至 runner 临时隔离目录
   并记录在 `omitted.json`；setup 日志超限仅省略，probe 证据超限或任何私钥材料会使步骤非零退出
   （artifact 仍上传 bounded 内容）。

## 本地复现命令（在 `macos-15` arm64 runner/主机）

以下为可入库文本命令（不依赖被 `.gitignore` 忽略的 `.cmd`）；本地 Windows/WSL 无法运行
macOS 探针，仅可做 `--help`、平台保护与脚本/文档检查：

```bash
# 0) 路径（与 workflow 一致；run id 任取）
root="$RUNNER_TEMP/23c-macos-tls-local"
mkdir -p "$root/receipt/setup" "$root/prepare-receipt" "$root/work"
export TLS_WORK="$root/work" TLS_TARGET="$root/target" TLS_RECEIPT="$root/receipt"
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

# 3) 探针
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/probe-macos-tls.py \
  --repo "$PWD" \
  --core "$TLS_TARGET/debug/xiao-core" \
  --runtime "$FIXTURE_OUT/libxiao_runtime.a" \
  --http "$FIXTURE_OUT/http/libxiao_runtime_http.a" \
  --sdk "$OBF_SDK" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --work "$TLS_WORK" \
  --receipt "$TLS_RECEIPT/probe"

# 4) 独立复核（CI 在 finalize 前以显式 manifest/fixture 路径运行）
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-tls.py \
  --receipt "$TLS_RECEIPT" --repo "$PWD" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --fixture-archives "$FIXTURE_OUT/archives.json" \
  --output "$TLS_RECEIPT/verification.json"

# 5) 收尾/索引/安全扫描（失败时也运行）
python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/finalize-macos-tls.py \
  --receipt "$TLS_RECEIPT" --repo "$PWD" \
  --prepare-receipt "$OBF_RECEIPT" --fixture-output "$FIXTURE_OUT" \
  --core "$TLS_TARGET/debug/xiao-core"
```

## 证据导入与复核

1. 中枢推送本分支触发 workflow，下载固定名称 artifact
   `ollvm-macos-tls-<run_id>-<run_attempt>`，解压后检查 `index.json`、`ci.json`、
   `omitted.json`（应为空/无 omitted）、无 `server-key*`/`untrusted-key*` 私钥文件、
   单文件 <1MiB。
2. 若运行成功（`probe/summary.json` 中 `execution_complete=true`、`complete=true`、
   `capabilities_complete=true`、`blocked_variants=[]`，且 `verification.json` 通过），
   将 artifact 内容按目录结构导入为
   `docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-v1/`，保留
   `probe/`、`setup/`、`ci.json`、`verification.json`、`index.json`。
3. 导入后本地独立复核（Windows/WSL 均可）：

   ```bash
   python3 docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos/verify-macos-tls.py \
     --receipt docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/macos-v1
   ```

   该命令默认读取 `setup/compiled-macos-manifest.json` 与
   `setup/fixture-archives.json`，并对照仓库 `macos.json` 模板的不可变字段。
4. 更新 [crypto-cli 回执](../README.md) 的 macOS 行/章节，写明 run/job/attempt/HEAD、
   构建与运行数、pass 计数、材料 SHA、`ci.json` 记录的工具版本与验证结论；失败或部分
   运行另存为 `macos-<...>` 历史目录并保留真实 `complete=false`/`omitted`，不覆盖旧证据。

## 本地预检（非 macOS 证据）

Windows 本机预检记录见 [checks/local-validation.json](checks/local-validation.json)：Python
`py_compile`、actionlint 1.7.7、workflow YAML/路径合同、探针 `--help` 与非 macOS 平台保护
（明确失败且不创建 work/receipt）、`check:docs`/`check:usedocs`/`check:layout`，以及在
`D:/Temp` 用合成 receipt 对 verify/finalize 逻辑做的边界测试（不提交、不冒充 macOS 结果）。
原始日志见 [checks/py-compile.log](checks/py-compile.log)、
[checks/actionlint.log](checks/actionlint.log)、[checks/workflow-contract.log](checks/workflow-contract.log)、
[checks/docs-gates.log](checks/docs-gates.log)。这些本地检查不证明 macOS 准备脚本、链接、
Python ssl/OpenSSL 或实际 CLI TLS 行为；真机结论只来自后续 CI artifact。

## 已知风险与未覆盖

- **未真机验证前**：workflow 语法/actionlint、Python 语法与平台保护仅本机检查；macOS
  `prepare-macos-product.py`、observer 插件构建、fixture 归档、实际 CLI 链接/TLS 行为
  均待 push 后真实 runner 证据。
- **Homebrew/LLVM 与 runner 镜像**：prepare 脚本逐项断言 LLVM `23.1.7_1`、LLD
  `23.1.7`、bottle SHA、formula 闭包与 source patch/树身份；若 GitHub 更新 `macos-15`
  镜像或 bottle 漂移会快速失败并保留 `prepare.log`/`brew-*.json`。
- **runner 容量/时间**：brew 安装与 CMake 观测插件 `-j 2` 构建较慢；job 超时 120 分钟，
  单次 CLI 构建 380 秒、单次运行 15 秒；任何超时/非预期错误直接失败并保存 partial
  receipt。
- **Python ssl 与 OpenSSL CLI**：工作流在准备步骤前要求 `python3` 的 `ssl.HAS_TLSv1_3`
  并记录 OpenSSL 版本；探针用 `openssl pkey` 转换 B7 PKCS#8 私钥、`openssl ca -selfsign`
  生成覆盖固定墙钟的不受信同名证书。若 macOS runner 的 LibreSSL/OpenSSL 选项不兼容，
  探针会失败并把 `openssl-*.stdout/stderr.log` 保存进 receipt，需要另行适配后再真机重跑。
- **fixture 路径大小写**：探针引用 B7 fixtures 与仓库源文件均按已提交大小写；macOS
  APFS 默认大小写不敏感，若克隆/工作区路径大小写漂移，`include_bytes!` 或 fixture 读取
  会失败并显式报错，不会改用生产根。
- **夹具身份与生产边界**：所有成功身份绑定本次独立构建的 fixture HTTP/Runtime SHA，
  features 为 `b8-evidence`/`tls-test-support`；不发布该归档、不写成生产信任根或默认
  权限扩展。核心为同 HEAD 隔离构建，128× 策略与清单模板不变。
- **未覆盖**：受信证书但错误 DNS SAN（仍需隔离签发材料）、混淆运行内部句柄/分配器/
  pool/响应计数归零、更广 TLS close/drain 并发或压力矩阵、其它 pass 组合（如 `-O1`）、
  完整 CLI 测试全集与发布签收；本批不据此关闭 R4 或宣称 TLS 全范围覆盖。
