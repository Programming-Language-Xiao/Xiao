# 23C-MACOS-DEEP-CFG macOS arm64 真机证据（待导入）

本目录为 23C-MACOS-DEEP-CFG（深/宽/嵌套控制流 plain vs O0 三 pass 实际 CLI 压力）
的 **导入模板**。**当前尚未在 macOS 真机运行，状态 `not_run`**；需由中枢推送
`codex/23a-ollvm-probe` 触发
[ollvm-macos-deep-cfg.yml](../../../../../../../.github/workflows/ollvm-macos-deep-cfg.yml)
后下载 artifact 导入本目录，并把本 README 替换为真实记录（保留本模板历史或另存）。

- 工作流：`OLLVM 23 isolated macOS arm64 deep CFG probe`，
  [ollvm-macos-deep-cfg.yml](../../../../../../../.github/workflows/ollvm-macos-deep-cfg.yml)；
  `runs-on: macos-15` arm64、单 job `timeout-minutes: 120`、`permissions: contents: read`。
- 触发：`workflow_dispatch` + 临时 `push: branches: [codex/23a-ollvm-probe]`（供中枢推送
  触发；导入证据后由中枢移除 `push` 触发，只留 `workflow_dispatch`；本批不自行 dispatch）。
- artifact：`ollvm-macos-deep-cfg-<run_id>-<run_attempt>`（固定名，`if: always()`，
  `if-no-files-found: error`，保留 30 天）；单文件 `<1MiB`，超限 setup 源仅记
  `omitted.json`（字节/SHA/原因），probe 证据超限或私钥材料使收尾失败但仍上传 bounded
  receipt。
- 待填：run id / attempt / HEAD / runner 镜像 / `ci.json` outcomes / `macos-deep-cfg.json`
  outcomes / `probe.stdout.log`/`probe.stderr.log` / `verification.json` / `probe/summary`
  等价记录（各样本 plain 与三 pass 实际 success 或拒绝 code/stage、wall/RSS 采样下界、
  IR 增长、cache/身份/旧产物保护结论）。
- 预期覆盖：实际 Bun CLI `cli/ts/src/main.ts`，O0 plain（`--emit-llvm`）与三 pass
  `-fla -bcf -sub --obf-seed 1`，样本 `wide-16`/`deep-8`/`deep-24`/`nested-loops`/
  `condition-empty`（源码与 `../sources/` 字节/SHA 一致）；plain 预期 exit 0、
  stderr 空、stdout `1\n0\n136\n`、`1\n0\n1\n`、`1\n0\n1\n`、`6\n`、空；三 pass 按真实结果
  记录成功或允许的 OBF-007/OBF-008 预算/结构拒绝（历史 Windows stress 见
  [../README.md](../README.md)，不强制全部成功，也不把拒绝写成成功）。
- 预期材料：`setup/compiled-macos-manifest.json` 与产品
  [macos.json](../../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json)
  不可变字段一致，`xiao-core`/`libxiao_runtime.a` 由同 HEAD 隔离构建；无生产
  Runtime/ABI/协议/工具清单/默认权限/registry/128×/64MiB/300s/1GiB 策略改动。
- 导入后本地独立复核（默认读取本目录 receipt；Python 标准库即可）：

  ```bash
  python3 docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/verify-macos-deep-cfg.py \
    --receipt docs/DevDocs/assets/23c/entry-20261215/macos-deep-cfg/macos-deep-cfg-v1
  ```

- 脚本与设计、断言、风险及未覆盖见 [../README.md](../README.md)、
  [../probe-macos-deep-cfg.py](../probe-macos-deep-cfg.py)、
  [../verify-macos-deep-cfg.py](../verify-macos-deep-cfg.py) 与
  [../finalize-macos-deep-cfg.py](../finalize-macos-deep-cfg.py)。
- 未覆盖：完整 macOS 1B 物料矩阵/EH/TAPI/CRT 变体、真实 `>64MiB` 输入/目标、运行期
  RSS/吞吐、精确瞬时编译器 RSS、完整 CLI 全集、独立复审与发布签收；本证据不宣称 R4
  关闭或 23E 可发布。
