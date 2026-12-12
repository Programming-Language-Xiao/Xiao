# CI-OPS 两层 CI 回执（2026-12-12）

已实施，未 commit / push。仅修改两个 workflow 与本目录回执。未运行产品测试、未改产品、测试、锁、契约或 registry。静态验证通过；远端耗时和修复后命中率待中枢实测，不能宣称已达到 25 分钟。

## 触发与矩阵

| 层 | 触发 | 内容 |
| --- | --- | --- |
| 快速 | push、PR、dispatch tier=fast | workspace gates（Clippy、lock、docs、UseDocs、layout、coverage 等原 run.sh）；默认 workspace tests、B1 VM、benchmark 自检；原 deterministic-size/security jobs；Windows/Linux/macOS 并行 B8 产品/夹具归档 ABI、HTTP/metadata/VM/native 教程、宿主探针、压力 |
| 全量 | 每日 UTC 18:17（北京时间次日 02:17）、dispatch tier=full（默认）、release published | 快速内容 + 原 native 构建与 ignored 历史矩阵、B3–B7 教程/资源/探针与全部性能、B8 性能 |

发布前使用 `workflow_dispatch tier=full`；published 是发布后的补充验证，不能替代发布前 dispatch。原 B1/B2 手动性能输入保留，使用时选择 full；原 selection guard 保持。schedule 使用默认分支，需工作流进入默认分支才会生效。

快速 native 状态保持 `Native differential regression (Windows/Linux/macOS)`；全量为 `Native full regression (...)`。workspace gates/default tests 状态名保持。未修改分支保护设置，中枢应核对快速必需状态。全量仍 fail-fast=false；所有原退出码、审计和证据步骤保留，没有 continue-on-error。B5D macOS 失败依然导致全量 job failure，后续 `!cancelled()` 证据继续执行，不会改写为 skipped。

路径过滤保留，workspace gates 补充 `core/rust/**` 与 maintenance workflow，避免 Rust 改动漏跑。并发组保留 workflow/ref 维度，补 event/tier，避免 push 取消夜间/全量。

## 缓存调查与修复

基线 run 48938081181 attempt 2 的三平台原始日志、jobs JSON 与提取结果 `cache-baseline.json` 在本目录。三个平台 restore 命中 3/3，exact 命中 0/3；**有效 target 命中 0/3**：日志中的路径为 `core/rust/core/rust/target`，实际产物在 `core/rust/target`。恢复包约 25 MB，不能把 registry restore 命中算作构建复用。Windows/Linux 有保存尝试；macOS job 失败且旧配置未开启 cache-on-failure，没有保存尝试。Windows 保存约 26.65 MB，仍对应错误目录。

修正为 workspace-relative `core/rust -> target`，父目录递归覆盖 `target/fixed`、`target/b8-fixture`（不重复列 workspace）；B8 fixture 从临时目录移入独立持久 target，产品/夹具仍独立构建和核验。开启 workspace crates 缓存，避免只保留依赖；native 快速/全量共享 job key，OS、架构、Rust 工具链、manifest/lock 仍由 rust-cache 自带键隔离。新前缀 ci-ops-v1 避免沿用错误缓存。PR 只恢复，其余事件可保存；maintenance 开启失败保存，不影响失败状态。workspace gates 新增相同 action 的目标缓存（含 benchmarks/research）。缓存下载/保存失败不替代 Cargo 重新构建和原门禁。

修复后命中率：**未知，尚无远端运行**。native step summary 输出 exact-hit；需结合 restore 日志、实际 target 路径、Cargo fresh/finished 与 post-save 日志判断有效复用。文档依据：[rust-cache README](https://github.com/Swatinem/rust-cache#usage)，已归档本次读取版本。action 保持既有版本风格，无新增 action；基线 v2 解析为 d1527c8f67ef9af357290475d4af4b0fab8f12e0。

## 耗时、验证与风险

基线：Windows 106.7、macOS 90.7、Linux 64.8 分钟；workspace gates/default 各约 13.9。快速层移出 Windows 约 40.7 分钟的已知历史步骤（B6D 21.3、B3-7F 6.1、B3-5E 4.8、B4E 4.6、B5D 3.3），并移出其余历史矩阵；这不是新墙钟实测。“构建”31.9 分钟包含大量原生测试，不能视作纯 release 编译耗时。

B8 原步骤约 12.7 分钟，快速层只移出其中性能部分；以此加安装/恢复开销，预估暖缓存快速墙钟约 15–25 分钟，属待验证预算，不保证冷启动达标。达到 25 分钟相对 Windows 基线将减少至少 81.7 分钟（76.6%）；本次实际加速未知。缓存体积/传输、归档 ABI 检查和本机无法模拟三平台 runner 是主要不确定项；B5D 原有 macOS 失败不在本批修复范围。

actionlint 1.7.12 校验两个修改 workflow 退出 0（关闭本机缺失的 shellcheck/pyflakes）；PyYAML 解析全部 workflow，保全脚本逐项核对旧 native 命令、步骤与失败传播。`git diff --check` 通过。日志见 logs，机器结果见 verification.json。未执行 GitHub schedule、dispatch 或发布。

中枢验收：推送后记录一次冷快速、同锁/工具链后续源码改动的暖快速及三平台 full dispatch；核对关键状态和 B5D macOS 明确失败、B8 性能全量运行、target 缓存保存/恢复及实际墙钟。新键首次冷构建无法复用旧错误 target 缓存。

## 中枢初审收紧复核

读取基线 action SHA `d1527c8f67ef9af357290475d4af4b0fab8f12e0` 的源码，归档在 logs/rust-cache-{config,workspace,save,cleanup}.ts。config.ts 第 146–150 行逐条 split 并 push Workspace，无重复根目录拒绝或去重；第 276 行将 target 加入缓存路径。cleanup.ts 的 cleanTargetDir 递归处理嵌套目录；save.ts 逐 workspace 清理。重复条目可解析但无必要，会重复 metadata/清理工作。maintenance 四个缓存步骤已全部简化为单条 `core/rust -> target`。workspace-gates 三个独立根目录各有 Cargo.toml，仓库 .cargo/config.toml 没有 target-dir 覆盖，因此 benchmarks/research 的 target 相对路径正确；target 可在首次构建时创建，无需检出时已存在。

B8 fast 依赖审计：三平台 Setup native tools 只有 OS 条件，没有 full 条件，先于 B8；通过 GITHUB_ENV 提供 CLANG/LLVM_AS/LLC（以及 STRIP、目标三元组），Windows 另持久化 MSVC INCLUDE/LIB/LIBPATH 与 linker 路径。B8 步骤内部从 CLANG 同目录设置 LLVM_AR/LLVM_NM，在首次 archives 调用前完成；product/fixture 构建后设置 RUNTIME_LIBRARY/B8_FIXTURE_LIBRARY，再调用 native/pressure。archives 需要的 Rust 1.96、Cargo locked wrapper 在 job 前置步骤安装。native 的 common.TOOLS 为 CLANG/LLVM_AS/LLC/RUNTIME_LIBRARY，其另需 FIXTURE_LIBRARY/NM；均有来源，不依赖 full build。

B8 performance 在 YAML 顺序上紧随 native，单独设置 AR/NM 和目标/job ID；增加前置 native outcome 显式检查。保持 `!cancelled() && full`，即便前面的历史矩阵失败也会执行；若 B8 前置失败，performance 明确报依赖失败，避免用 skipped 隐藏全量失败。native 成功时 archives 和 pressure 文件已由同一步骤产生且退出码已检查。证据上传保持 `!cancelled()`。

本轮重新执行 actionlint、全 workflow PyYAML、步骤保全和新增缓存/B8 依赖断言、git diff --check，全部通过。仍未远端实测，修复后命中率、实际耗时及 25 分钟目标均待中枢验证。未 commit/push。
