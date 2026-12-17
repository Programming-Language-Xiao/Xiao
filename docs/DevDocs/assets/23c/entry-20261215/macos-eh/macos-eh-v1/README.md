# 23C-MACOS-EH macOS arm64 首跑证据（run 50091427118，partial）

- 工作流：`OLLVM 23 isolated macOS arm64 EH probe`；run `50091427118` attempt 1，HEAD `2fd3e01f8259367117aae8e62cf4f789232e8edc`，runner `macos-15` arm64（image `20261215.0602.1`）；artifact `ollvm-macos-eh-50091427118-1` 导入本目录。
- 结果：**partial / complete=false / evidence_valid=true**（`ci.json` outcomes prepare/build success、probe/verify failure；`summary.json`）：
  - 固定 282 xollvm 源/observer patch/LLVM 23.1.7 bottle/清单身份校验通过（source inventory 7df20a09…、applied tree 4f5272bc…）；固定插件实际 CLI 基线 **success**（core SHA `3f813936…`）。
  - `-fdwarf-exceptions` 候选完整构建（51 C++ commands，arm64 dylib SHA `96def4da…`，依赖匹配固定 LLVM），实际 CLI plain 成功、O0 FLA initial/repeat 成功（15.6s/15.0s），FLA 生效、输出/身份/缓存 miss→hit 校验通过（core SHA `6c210544…`）。
  - `-fsjlj-exceptions` 候选在 Darwin arm64 上 **plugin build 阶段 clang-23 崩溃**（`sjlj-build` exit 1，not_run），未能形成可加载插件；未伪造装载拒绝。
  - 因 SJLJ 未能产出真实 success/rejected 结果，probe 返回 `complete=false`、`eh_loader_negative_observed=false`，workflow verify 门禁失败；证据仍按 bounded artifact 保存（无 >1MiB 文件/私钥）。
- 结论/边界：macOS arm64 上固定工具链支持 DWARF EH 候选正常加载与 FLA 执行；SJLJ EH 负例在 macOS 无法通过该 flags 构造（not_run），Windows EH 装载负例未验证；跨模块 EH 异常传播与 macOS 1B/其它物料矩阵仍未覆盖。工作流临时 push 触发已移除（保留 `workflow_dispatch`）。
