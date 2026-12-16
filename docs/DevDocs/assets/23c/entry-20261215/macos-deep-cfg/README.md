# 23C-MACOS-DEEP-CFG：macOS arm64 深/宽/嵌套控制流压力探针

本目录为 `macos-15` arm64 独立轻量 CI 工作流与探针/复核脚本，用实际 Bun CLI 对
5 个来自 [perf-128-revalidation](../perf-128-revalidation/README.md) 的深/宽/嵌套
控制流对抗样本执行 plain 与 O0 三 pass 构建，记录真实成功/拒绝、输出/退出一致、
128×身份、缓存、旧产物保护、墙钟与 RSS 采样及无超时/孤儿。**当前状态：已在 `macos-15`
arm64 真机成功运行（run `49893736704`，HEAD `0818e696`，13 builds：11 success / 2 rejected），
结果导入 [macos-deep-cfg-v1/README.md](macos-deep-cfg-v1/README.md) 并经本地 verify 复核；
首跑 `49888096451` attempt 1 cancelled、attempt 2 探针变量遮蔽 KeyError，修复后全绿。**
本批不改生产 Runtime/ABI/协议/工具清单/默认权限/registry/128×/64MiB/300s/1GiB 策略或根
README；临时 push 触发已在证据提交中移除（只保留 workflow_dispatch，未入默认分支前不可直接
dispatch）；旧证据不改写。

## 样本选择与预期

样本源文件复制自 perf-128-revalidation stress 定义（本目录 `sources/` 自包含，
逐字 LF 字节与下表 SHA256 一致）；plain 预期均为 exit 0、stderr 空、stdout 如下。

| 样本 | 形状 | 字节 | SHA256 | plain 预期 stdout | 历史 Windows stress 实际（参考） |
| --- | --- | --- | --- | --- | --- |
| [wide-16](sources/wide-16.xiao) | 16 连续条件链 | 805 | `8038c111...63fe64b2` | `1\n0\n136\n` | OBF-008/unsupported-skip（旧 HEAD） |
| [deep-8](sources/deep-8.xiao) | 8 层嵌套条件 | 804 | `210b4e1e...a370c90d` | `1\n0\n1\n` | success（IR 增长约 81.7×） |
| [deep-24](sources/deep-24.xiao) | 24 层嵌套条件 | 4452 | `5a5e5f25...e79955337` | `1\n0\n1\n` | OBF-008/unsupported-skip（旧 HEAD） |
| [nested-loops](sources/nested-loops.xiao) | 双层循环+分支 | 171 | `6c95abfa...9d44cc891f` | `6\n` | OBF-008/unsupported-skip（旧 HEAD） |
| [condition-empty](sources/condition-empty.xiao) | 空输出条件（增长拒绝） | 41 | `da42fd07...7ca4072e` | 空 | OBF-007/ir-growth-or-size（约 177×） |

完整 SHA256 见探针与复核脚本常量及 [checks/contracts.json](checks/contracts.json)。
历史 stress 记录见 [windows-stress](../perf-128-revalidation/windows-stress/README.md)。
探针与独立复核**冻结逐样本期望**（与已归档 `macos-deep-cfg-v1` 实际结果一致）：
`wide-16`/`deep-8`/`deep-24` 必须三 pass success 并完成 repeat 缓存命中；
`nested-loops` 必须 `X11-CLI-OBF-008/zero-changed` 拒绝；`condition-empty` 必须
`X11-CLI-OBF-007/ir-growth-or-size` 拒绝；5 个 plain 构建必须全部 success。环境/超时/
内存/作业/预算限流类 stage（如 `time-or-memory-budget`、`memory-budget`、`budget-job-*`、
`pass-budget-throttled` 等）不再作为固定样本允许结果；成功样本拒绝、拒绝样本成功、
缺 repeat 或 stage 不符均使探针/verify 失败。已归档 `macos-deep-cfg-v1/` 中旧
`allowed_rejections` 字段保留当时的历史宽集合；v1 实际逐项结果符合上述冻结期望，
verify 不依赖该历史字段。

## 探针与断言

- 入口 [probe-macos-deep-cfg.py](probe-macos-deep-cfg.py) 仅在 `darwin/arm64` 运行；
  非 macOS 主机以明确错误退出且不创建 work/receipt 或摘要（不伪造 macOS 证据），
  并提供 `--self-check` 测试解析/拒绝契约。
- 每样本两类构建：plain `-O0 --json --emit-llvm plain.ll` 与三 pass
  `-O0 --json -fla -bcf -sub --obf-seed 1`，均调用实际 Bun CLI（`cli/ts/src/main.ts`）；
  plain/triple 使用独立 fresh cwd、空 `XIAO_HOME` 与不存在的产品缓存；成功 triple 再执行
  一次同 cache repeat。旧产物以 sentinel 预置，拒绝必须保持原字节。
- 成功断言：CLI exit 0 且 JSON `exit_code=0`；运行二进制 exit 0、stdout/stderr 与 plain
  及上表逐字节一致；不发布辅助 IR；内嵌身份 `domain=xiao.obfuscation.v1`、
  `target=aarch64-apple-darwin`、`budget_policy=tools.budget=23c-128x-64MiB-300s-1GiB-v1`、
  `config.passes=['sub','bcf','fla']`、`seed='1'`、`optimization=0`、core SHA、tools 文件
  角色/SHA 与 compiled manifest 一致、runtime 归档 SHA 在链接输入中、三 pass 计数均 >0；
  缓存首次 miss、repeat hit、repeat EXE SHA 与身份逐字相等；只读观察 staging
  `input.ll`/`obfuscated.ll`/`embedded.ll` 重建 canonical final IR，必须匹配
  `final_ir_sha256`/`source_ir_sha256`、`final<=128×input` 且 `<=64MiB`；object/IR 快照 gzip
  与摘要存入 receipt（最后观察，只有身份匹配才称完整）。
- 允许拒绝（仅固定样本期望的精确单元）：`X11-CLI-OBF-007/ir-growth-or-size`（仅
  `condition-empty`）与 `X11-CLI-OBF-008/zero-changed`（仅 `nested-loops`）；探针与
  verify 均不再接受预算/资源/环境类其它 stage（超时、内存、作业、构建墙钟、
  `unsupported-skip` 等）。拒绝必须旧 EXE 保持、
  无新辅助 IR、缓存条目前后完全一致（fresh 目录为空）、无 identity/runtime 运行记录、
  无超时/孤儿；真实 code/stage/响应/观察快照原样保存，不重试覆盖。
- 墙钟：Python `perf_counter` 包住 CLI build 进程，包含工具发现/身份扫描/链接，与产品
  300s deadline 不同起点；外层 380s 硬等待只用于收割，超时杀进程组并记失败；每次运行
  二进制另有 30s 等待。文件系统/cwd 前后检查 `ps` 进程组与已观察后代，0.2s 后仍存活则
  记孤儿并失败。
- RSS：`/bin/ps` 请求 50ms 采样（实际间隔逐条记录）是**采样下界**，树求和重复计共享页，
  opt 与插件共享地址空间不可拆；短命 clang/linker 可能漏采；不清 OS 页缓存。单 PID
  采样峰值超过 1GiB 或成功构建未采到 Bun 路径、无样本均失败；不把采样树和当作单编译器
  硬上限证明。产物/构建日志记录墙钟、各 PID 峰值、树峰值与采样误差。
- 顶层摘要 `--summary` 含 `samples`/`records`/`host`/`materials`/`allowed_rejections`/
  `outcomes`/`complete`/方法/未覆盖与 `release_authorized=false`；`complete=true` 表示全部
  样本已按真实结果（success/rejected）完成且断言通过，不代表全部混淆成功。

独立复核 [verify-macos-deep-cfg.py](verify-macos-deep-cfg.py) 不运行产品/编译器，只复核
receipt：manifest 不可变字段与角色、材料摘要、样本源码字节、逐条 CLI/运行原始日志、
`gzip` RSS 重算峰值/间隔、旧产物/缓存/identity 字段、逐样本冻结期望（success/rejected
及精确 code/stage/repeat）、canonical IR 重算与
128×/64MiB、repeat 身份/EXE 相等、receipt 单文件 `<1MiB` 与私钥标记扫描。收尾脚本
[finalize-macos-deep-cfg.py](finalize-macos-deep-cfg.py) `if: always()` 收集 bounded
prepare/构建日志，生成 `ci.json`/`index.json`/`omitted.json`，将 `>=1MiB` setup 源移出并
记录，probe 证据超限或任何私钥材料使收尾非零退出（artifact 仍上传 bounded 内容）。

## 工作流触发、artifact 与导入

- 新工作流 [ollvm-macos-deep-cfg.yml](../../../../../../.github/workflows/ollvm-macos-deep-cfg.yml)，
  单 job `macos-deep-cfg-arm64`：`runs-on: macos-15`（arm64；Intel 无 brew bottle 不可用），
  `timeout-minutes: 120`，`CARGO_BUILD_JOBS=2`，`permissions: contents: read`，concurrency
  按 ref 串行不取消在途。
- **触发**：当前工作流**仅 `workflow_dispatch`**；临时 `push: branches: [codex/23a-ollvm-probe]`
  在运行 `49893736704` 时用于推送触发（`ci.json` 的 `event=push` 属该段历史，不设置
  `paths` 过滤以免漏掉运行期依赖变更），已于 `47a90d5b` 移除。工作流尚未进入默认
  分支前不能直接 GitHub dispatch；移除 push 前的旧合同日志另存
  [checks/workflow-contract-push-era.log](checks/workflow-contract-push-era.log)，当前
  `check-contracts.py`、`checks/workflow-contract.log` 与 `checks/contracts.json` 均按
  dispatch-only 校验并含缺 `workflow_dispatch`/错误触发负例。
- 步骤：复用 [prepare-macos-product.py](../../../23b/entry-20261213/prepare-macos-product.py)
  校验 Homebrew LLVM `23.1.7_1`/LLD/依赖闭包并构建观测插件、生成
  `compiled-macos-manifest.json` 后 `cmp` 产品 [macos.json](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json)；
  在隔离 `$DEEP_TARGET` 构建 `xiao-core`（debug）与 `xiao-runtime --lib`（release）；运行探针；
  运行独立复核；`always()` 收尾并上传 artifact。
- artifact 固定名 `ollvm-macos-deep-cfg-${{ github.run_id }}-${{ github.run_attempt }}`，
  `if: always()`、`if-no-files-found: error`、保留 30 天。目录布局（起点
  `$RUNNER_TEMP/23c-macos-deep-cfg-<run>-<attempt>/receipt`）：

  ```text
  ci.json                     运行/平台/工具/outcomes/材料摘要/omitted/problems
  index.json                  全部文件小写相对路径、字节数、SHA256
  omitted.json                仅当 setup 超限或安全隔离时出现（不含内容）
  verification.json           verify-macos-deep-cfg.py 独立复核
  probe.stdout.log / probe.stderr.log, verify.stdout.log / verify.stderr.log
  macos-deep-cfg.json         探针汇总（records/samples/host/materials/outcomes）
  setup/
    tool-versions.txt, bun-install.log, core-build.log, runtime-build.log,
    core-sha256.txt, runtime-sha256.txt,
    prepare.log, compiled-macos-manifest.json, host.json, brew-*.json,
    source-identity.json, dependencies.json, tapi-samples.json 等 bounded 准备回执
  probe/
    sources/<name>.xiao
    <name>-plain/{cli.*,run.*,plain.ll,rss-samples.jsonl.gz,record.json}
    <name>-triple/{cli.*,run.*,identity.json,*.ll.gz,report.json.gz,backend.o.gz,
                   rss-samples.jsonl.gz,record.json}（拒绝时无 identity/run）
    <name>-triple-repeat/{cli.*,run.*,identity.json,rss-samples.jsonl.gz,record.json}
  ```

- **导入步骤（中枢/后续）**：下载固定名称 artifact；检查 `index.json`、`ci.json`、
  `omitted.json`（仅允许 setup 超限记录字节/SHA 与原因）、无 `server-key*`/
  `untrusted-key*`/`*.pk8`/私钥标记、receipt 单文件 `<1MiB`；把 receipt 内容导入
  `macos-deep-cfg-v1/`（模板见
  [macos-deep-cfg-v1/README.md](macos-deep-cfg-v1/README.md)），用真实 run/attempt/HEAD/
  runner、结果与验证结论替换模板；保留旧证据不改写。导入后本地独立复核：

  ```bash
  python3 docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/verify-macos-deep-cfg.py \
    --receipt docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/macos-deep-cfg-v1
  ```

  复核只需 Python 标准库；若失败/部分运行，保留真实 `complete=false`/日志/`omitted`
  与 quarantine 记录，不覆盖旧证据；临时 `push` 触发已在 `47a90d5b` 移除，当前 workflow
  仅保留 `workflow_dispatch`。

## 本地复现命令（`macos-15` arm64 runner/主机）

命令以文本给出，不链接被 `.gitignore` 忽略的 `.cmd`；本地 Windows/WSL 只能做语法/合同/
平台保护检查，不能执行真实探针：

```bash
root="$RUNNER_TEMP/23c-macos-deep-cfg-local"
mkdir -p "$root/receipt/setup" "$root/prepare-receipt" "$root/work" "$root/target"
export DEEP_WORK="$root/work" DEEP_TARGET="$root/target" DEEP_RECEIPT="$root/receipt"
export OBF_WORK="$root/prepare-work" OBF_RECEIPT="$root/prepare-receipt"
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0

python3 docs/DevDocs/assets/23b/entry-20261213/prepare-macos-product.py > "$OBF_RECEIPT/prepare.log" 2>&1
cmp "$OBF_RECEIPT/compiled-macos-manifest.json" core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json

bun install --frozen-lockfile > "$DEEP_RECEIPT/setup/bun-install.log" 2>&1
CARGO_TARGET_DIR="$DEEP_TARGET" cargo build --locked --manifest-path core/rust/Cargo.toml \
  --config profile.dev.package.sha2.opt-level=3 -p xiao-driver --bin xiao-core -j 2 \
  > "$DEEP_RECEIPT/setup/core-build.log" 2>&1
CARGO_TARGET_DIR="$DEEP_TARGET" cargo build --locked --release --manifest-path core/rust/Cargo.toml \
  -p xiao-runtime --lib -j 2 > "$DEEP_RECEIPT/setup/runtime-build.log" 2>&1

python3 docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/probe-macos-deep-cfg.py \
  --repo "$PWD" --core "$DEEP_TARGET/debug/xiao-core" \
  --runtime "$DEEP_TARGET/release/libxiao_runtime.a" --sdk "$OBF_SDK" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --work "$DEEP_WORK" --receipt "$DEEP_RECEIPT/probe" \
  --summary "$DEEP_RECEIPT/macos-deep-cfg.json"

python3 docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/verify-macos-deep-cfg.py \
  --receipt "$DEEP_RECEIPT" --repo "$PWD" \
  --manifest "$PWD/core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json" \
  --output "$DEEP_RECEIPT/verification.json"

python3 docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/finalize-macos-deep-cfg.py \
  --receipt "$DEEP_RECEIPT" --repo "$PWD" --prepare-receipt "$OBF_RECEIPT" \
  --core "$DEEP_TARGET/debug/xiao-core" --runtime "$DEEP_TARGET/release/libxiao_runtime.a"
```

## 本地检查（非 macOS 证据）

`checks/` 目录记录本地预检：[py-compile.log](checks/py-compile.log)、
[actionlint.log](checks/actionlint.log)、[workflow-contract.log](checks/workflow-contract.log)
（移除 push 前的旧日志另存 [workflow-contract-push-era.log](checks/workflow-contract-push-era.log)）、
[docs-gates.log](checks/docs-gates.log)、[contracts.json](checks/contracts.json) 与
[local-validation.json](checks/local-validation.json)。[check-contracts.py](check-contracts.py)
按 dispatch-only 检查 workflow YAML/路径/artifact/触发合同，并验证缺 `workflow_dispatch`、
含 `push`、仅 `push`、额外 `schedule` 4 个负例均失败；检查 probe/verify 样本、冻结逐样本
期望与收窄后的 2 个拒绝单元、`--self-check`、非 Darwin 平台保护（明确失败且不创建输出），
在临时目录构造 13-build 合成 receipt（5 plain success + 3 success+repeat + 1 OBF-007 +
1 OBF-008）验证 `verify-macos-deep-cfg.py` 与 11 类篡改拒绝（含成功改拒绝、环境失败 stage、
错误 stage、缺 repeat、拒绝改成功），以及 `finalize-macos-deep-cfg.py` 的 oversize setup
省略、私钥隔离与复核复跑。
这些合成 fixture 仅为合同测试，不冒充 macOS 结果；真实结论必须来自中枢触发后的 CI
artifact 与导入复核。

## 已知风险与未覆盖

- **runner 容量/时间**：Homebrew 安装、CMake 观测插件、隔离构建 core/runtime 加 5 样本
  10+ 次构建共用 120 分钟 job；慢 runner/排队/镜像更新可能超时或前置失败，此时收尾仍
  上传已得日志/partial，步骤失败不伪造成功。单次 CLI 外层 wall >300s 或 380s 未完成按
  失败处理，不改产品 300s 门槛。
- **平台 lowering/结构跳过**：历史 Windows/WSL 结果与固定 macOS 期望不同；当前固定
  5 样本按冻结期望校验（wide-16/deep-8/deep-24 success+repeat，nested-loops
  OBF-008/zero-changed，condition-empty OBF-007/ir-growth-or-size，plain 全 success）。
  若未来平台/工具链变化使结果偏离，探针/verify 失败，需复核并显式更新期望，不静默
  当作允许拒绝。
- **观察/采样局限**：staging 快照是只读竞态观察，最后读取可能不完整；成功必须与内嵌
  identity 匹配，失败则反映真实缺失而非填造。`ps` 采样是下界，实际间隔受进程调度影响，
  短命子进程/同秒 PID 复用可能漏检；孤儿检查依赖已观察后代与进程组，极短命孤儿仍是
  限制。运行二进制的 RSS/吞吐未测。
- **artifact 体积/私钥**：单文件 `<1MiB`；若某样本 IR gzip 或 identity 超限，收尾会移出
  并因 probe 证据缺失判失败（如实失败，可拆小样本或后续调整，不提交大文件）。探针不
  生成证书/私钥；收尾仍全量扫描私钥标记与可疑文件名。
- **未覆盖**：完整 macOS 1B 物料/负例矩阵、RTTI/EH/TAPI/CRT 变体、真实 `>64MiB` 输入/
  混淆后 `>64MiB` 目标、更广 `-O1`/其它 pass 组合、完整 CLI 全集、运行期 RSS/吞吐、
  精确瞬时编译器 RSS 证明、独立复审与发布/签收（`release_authorized=false`）。
