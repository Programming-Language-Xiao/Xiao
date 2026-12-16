# 本批检查结果

- `bun x tsc --noEmit -p tsconfig.json` 通过：`typecheck-final.log`。
- Windows/WSL parser/index 专项均为30 pass，0 fail，316 assertions：`ts-focused.log`、`linux-ts-focused.log`。
- Windows CLI 全集：264 pass / 5 skip / 1 fail，Git 冷启动 2 s 期限退出143：`ts-tests.log`。
- WSL CLI 全集：255 pass / 6 skip / 9 fail：`linux-ts-tests.log`。
  失败涉及 main 的多行输入及 repl/multiline 的缓冲/确认态/5 s 超时；这些文件本批未改。
  不将全集记作通过，未调整测试期限/断言；失败原因尚未完全诊断。
- Rust（WSL，串行 `-j 2`）：intrinsics 能力位1、native metadata5、VM全库39项通过。
  `rust-vm-capabilities.log` 的过滤命令为0项，不算通过覆盖；随后 `rust-vm-all.log` 实跑39项。
- `py_compile` 检查本批 probe/verification 脚本通过。
- docs/usedocs/layout 最终复查均通过：`docs-rechecked.log`、`usedocs-rechecked.log`、`layout-rechecked.log`。

原始 `summary.json` 保留初次调用错误：Python 直接调用 bunx.exe 时没有正确路由 tsc；
修正为 `bun x tsc` 后通过。初次 usedocs 的两个锚点已修正；docs-final 的 checks 目录
链接缺 README 已修正，不覆盖初次失败日志。最终修正均限于本批文档/执行命令。

当前核心/夹具真实 CLI 对照全部通过，不等于完整 CLI 测试集通过，也不等于 macOS、
TLS所有生命周期或发布签收通过。

## 23C-C2 v4 复查（2026-12-16）

- `bun x tsc --noEmit -p tsconfig.json` 通过：`typecheck-v4.log`。
- Windows/WSL parser/index 专项均 30 pass / 0 fail / 316 assertions：`ts-focused-v4.log`、`linux-ts-focused-v4.log`。
- `cargo fmt --manifest-path core/rust/Cargo.toml --all --check` 通过：`rust-fmt-v4.log`（空输出）。
- Python `py_compile`（probe/probe-capabilities/probe-example/cleanup-v4/verify-v4/check-v4）在 Windows/WSL 均通过：`python-syntax-v4.log`、`linux-python-syntax-v4.log`。
- 文档门禁 docs/usedocs/layout 均通过：`docs-v4.log`、`usedocs-v4.log`、`layout-v4.log`。
- `verify-v4.py` 独立复核通过：`v4-verification.json`，核对两平台 3 构建/9 运行、缓存 miss→hit、EXE SHA、FLA 身份/23 次变换、成功正文精确 `b"secure"`（程序与对端 hex `736563757265`）、信任失败/取消退出与能力 12 次调用、示例 4 个构建/运行。
- 汇总记录见 `v4-checks.json`、`linux-v4-checks.json`。原 v3 全集失败记录（Windows 1 / WSL 9）保持原样；本批未改产品代码，也未重跑 CLI 全集。

## 23C-TLS-PASSES v5 补证（2026-12-16）

- Windows：`bun x tsc --noEmit -p tsconfig.json` 通过（`typecheck-v5.log`）；parser/index 专项 30 pass / 0 fail / 316 assertions（`ts-focused-v5.log`）；`cargo fmt --manifest-path core/rust/Cargo.toml --all --check` 通过（`rust-fmt-v5.log`，空输出）；docs/usedocs/layout 门禁均通过（`docs-v5.log`、`usedocs-v5.log`、`layout-v5.log`）。
- WSL：parser/index 专项 30 pass / 0 fail / 316 assertions（`linux-ts-focused-v5.log`）；Python `py_compile` 通过（`linux-python-syntax-v5.log`）。另试跑 `check:docs`（221.9 s）与 `check:usedocs` 均通过（`linux-docs-v5.log`、`linux-usedocs-v5.log`）；`check:layout` 在 WSL 的 /mnt/d 全仓扫描未等待完成即中止，不计为通过，layout 以 Windows 结果为准。
- Python `py_compile`（`probe-v5.py`、`probe-capabilities-v5.py`、`verify-v5.py`、`cleanup-v5.py`、`check-v5.py`、`diagnose-sub.py`）在 Windows/WSL 均通过：`python-syntax-v5.log`、`linux-python-syntax-v5.log`。
- `verify-v5.py` 独立复核通过：`v5-verification.json`（日志 `verify-v5.log`）。核对两平台各 7 构建 / 33 运行、plain/FLA/BCF 三场景与 4 类 close/drain 每场景 6 次（3 变体×2 次）逐字一致且稳定、成功正文精确 `b"secure"`、FLA 23 / BCF 576 次变换与内嵌身份/HTTP 组件/归档摘要、缓存 miss→hit 与重复 EXE SHA、以及能力 v5 的 `-bcf` 未授权拒绝。复核同时断言 `-sub` / `-fla -bcf -sub` 为 blocked（`X11-CLI-OBF-007` / `pass-budget-throttled`，旧 EXE 保持、无新 IR/缓存）且两平台 `complete=false`，未把阻塞写成成功。
- 汇总记录见 `v5-checks.json`、`linux-v5-checks.json`。原 v3/v4 日志、全集失败记录与旧探针未改写；本批未改产品代码，也未重跑 CLI 全集。

## 23C-SUB-BUDGET / 23C-TLS-PASSES v6（2026-12-16）

- Windows：`bun x tsc --noEmit -p tsconfig.json` 通过（`typecheck-v6.log`）；parser/index 专项 30 pass / 0 fail / 316 assertions（`ts-focused-v6.log`）；`cargo fmt --manifest-path core/rust/Cargo.toml --all --check` 通过（`rust-fmt-v6.log`）；`cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-codegen-llvm --lib -j 2` 通过 102 passed / 0 failed / 3 ignored（`rust-codegen-v6.log`）；`cargo clippy ... -p xiao-codegen-llvm --all-targets -j 2 -- -D warnings` 通过（`rust-clippy-v6.log`）；Python `py_compile`（v6 probe/verify/cleanup/check/probe-capabilities）通过（`python-syntax-v6.log`）；docs/usedocs/layout 门禁均通过（`docs-v6.log`、`usedocs-v6.log`、`layout-v6.log`）。
- WSL：parser/index 专项 30 pass / 0 fail / 316 assertions（`linux-ts-focused-v6.log`）；Python `py_compile` 通过（`linux-python-syntax-v6.log`）；`cargo fmt --check` 通过（`linux-rust-fmt-v6.log`）；`cargo test ... -p xiao-codegen-llvm --lib -j 2` 通过 103 passed / 0 failed / 5 ignored（`linux-rust-codegen-v6.log`，平台条件测试数不同）；`check:usedocs` 通过（`linux-usedocs-v6.log`）；layout 以 Windows 结果为准（v5 已记录 WSL layout 全仓扫描未完成）。
- `verify-v6.py` 独立复核通过：`v6-verification.json`（日志 `verify-v6.log`）。核对两平台各 9 构建 / 55 运行（plain、FLA、BCF、SUB、三 pass 各 3 场景 + 4 类 close/drain×2）、缓存 miss→hit 与重复 EXE SHA、内嵌身份与 HTTP 组件/归档 SHA、成功正文精确 `b"secure"`（hex `736563757265`）、FLA 23 / BCF 576 / SUB 2 与三 pass SUB 2+BCF 576+FLA 22 次变换；从内嵌报告逐函数重算零候选记录并与摘要一致（`-sub`：SUB 23；三 pass：SUB 23、BCF 1、FLA 0；含 `xiao_application_main`，均 `eligible=false, transformations=0, changed=false, reason=no_eligible_sites`）；内嵌身份不保留 `budget_limited` 原字段，零候选接受由 v5 诊断、产品修复与 v6 构建成功共同支持；三 pass 的 `xiao_entry` flattening `too many blocks` 结构跳过不计入 changed/transformations；close/drain 每场景 5 变体×2=10 次且逐字一致稳定；能力 v6 两平台各 2 次实际 CLI（`-sub`、`-fla -bcf -sub` 未授权）均 `X06-RUNTIME-026` 且保旧 EXE/无新 IR/无成功缓存。
- 汇总记录见 `v6-checks.json`、`linux-v6-checks.json`。核心重建日志与身份见 `core-build-{windows,linux}-v6-{initial,fix}.log` 与 `../v6-core-build.json`。初跑探针 KeyError 证据保留于 `../linux-v6-initial-probe-error/`，`too many blocks` 结构跳过中间证据保留于 `../linux-v6-initial-unsupported-skip/`，旧核心能力中间证据保留于 `../linux-capabilities-v6-initial-core/`；最终成功以 `../windows-v6/`、`../linux-v6/`、`../windows-capabilities-v6/`、`../linux-capabilities-v6/` 为准。原 v5/v4/v3 日志与 v5 失败证据未改写；未重跑 CLI 全集。

## 23C-TLS-EDGE（2026-12-16）

- Windows：`bun x tsc --noEmit -p tsconfig.json` 通过（`typecheck-edge.log`）；parser/index 专项 30 pass / 0 fail / 316 assertions（`ts-focused-edge.log`）；docs/usedocs/layout 门禁均通过（`docs-edge.log`、`usedocs-edge.log`、`layout-edge.log`）；`cargo fmt --manifest-path core/rust/Cargo.toml --all --check` 通过（`rust-fmt-edge.log`，空输出）；`cargo test --offline --locked --release --manifest-path core/rust/Cargo.toml -p xiao-runtime-http --features xiao-runtime-http/b8-evidence --lib -j 2 -- b8_` 通过 3 passed / 0 failed / 0 ignored（`b8_1_http_client`、`b8_2_http_server`、`b8_3b_http_abi`；`rust-fixture-test-edge.log`）；Python `py_compile`（probe-edge/verify-edge/cleanup-edge/check-edge）通过（`python-syntax-edge.log`）；`verify-edge.py` 通过（`verify-edge.log`）。汇总见 `edge-checks.json`。
- WSL：parser/index 专项 30 pass / 0 fail / 316 assertions（`linux-ts-focused-edge.log`）；Python `py_compile` 通过（`linux-python-syntax-edge.log`）；`cargo fmt --check` 通过（`linux-rust-fmt-edge.log`）；同命令 fixture Rust 测试通过 3 passed / 0 failed / 0 ignored（`linux-rust-fixture-test-edge.log`）；`check:usedocs` 通过（`linux-usedocs-edge.log`）；layout 以 Windows 结果为准。汇总见 `linux-edge-checks.json`。
- `verify-edge.py` 独立复核通过并写出 `edge-verification.json`：两平台各 5 构建 / 85 运行、新夹具归档 SHA 与原夹具对比（Windows Runtime 相同；WSL Runtime 因 LLVM `.llvm.<number>` 内部名称后缀重建变化，成员级差异见 `../edge-v1/fixture-linux/runtime-member-diff.json`；HTTP 均变化）、生产清单与源码 SHA、受信错误 SAN 与不受信对照（公开诊断逐字相同，peer 材料/场景不同）、8 类 close/drain 场景（含 4 个新时序）的重复与并发、3 组 4 并发无挂起/全回收且与单连接逐字一致、能力负例 `X06-RUNTIME-026` 及旧产物保护。
- Windows edge 探针必须在 Visual Studio Developer Command Prompt 环境运行（clang 链接探测/`cargo test` 需要 VS 环境）；初次尝试因缺 VS 环境在 clang 链接探测失败，修正运行环境后取最终证据。探针初版 `tls-partial-record-close` 未在发送半条 record 后立即关闭导致 `HTTP_TIMEOUT`，修正为 shutdown/close 后重跑两平台，最终为 exit 3 / `HTTP_TLS_FAILED`；中间记录不作为最终证据。
- 本批 Windows/WSL edge 未在 macOS 执行；后续 macOS edge run `49851999298`（attempt 1，HEAD `9dc8fdfb`，证据提交 `e2dee4a0`）已真机成功并导入 `../macos-edge-v1/`，`verify-macos-edge.py` 本地复核通过；当前工作流仅 `workflow_dispatch`（无 `push` 触发；取证期间的临时 push 触发已在 `e2dee4a0` 移除）。仍未覆盖：混淆 EXE 内部资源计数归零（`../edge-v1/internal-resources.json` 如实 not_run；Rust 未混淆补充测试 3 项通过含 `abi_http::tests::b8_3b_http_abi`，仅作补充）、可选 O1/其它 pass、完整 CLI 全集未重跑、macOS 1B。旧 v3–v6/macos-v1 日志未改写。
