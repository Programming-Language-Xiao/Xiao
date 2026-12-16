# 23C-MACOS-DEEP-CFG macOS arm64 真机证据（run 49893736704）

- 工作流：`OLLVM 23 isolated macOS arm64 deep CFG probe`（[ollvm-macos-deep-cfg.yml](../../../../../../../.github/workflows/ollvm-macos-deep-cfg.yml)），run `49893736704` attempt 1，HEAD `0818e696661cba0be32e12aff267e80b751db9c8`，runner `macos-15` arm64（macOS 15.8.3），artifact `ollvm-macos-deep-cfg-49893736704-1`。
- 结果：**success / complete=true**（`ci.json` outcomes prepare/build/probe/verify 全 success；`verification.json`；`macos-deep-cfg.json` 13 builds：11 success / 2 rejected）。导入后本地 `verify-macos-deep-cfg.py --receipt .` 通过（`13 builds 11 success 2 rejected`）。
- 历史：首跑 `49888096451` attempt 1 cancelled（无 runner）；attempt 2 探针因 `build_case` 内 `for sample in samples` 遮蔽参数导致 `KeyError('stdout')`（探针自身缺陷），修复 `0818e696` 重命名观测循环变量后本 run 全绿；未改断言/阈值/产品。
- 样本与结果（实际 Bun CLI `cli/ts/src/main.ts`，O0；plain `--emit-llvm`，三 pass `-fla -bcf -sub --obf-seed 1`）：
  - `wide-16` plain success（stdout `1\n0\n136\n`），三 pass success；repeat 缓存 hit/EXE 一致。
  - `deep-8` plain success（`1\n0\n1\n`），三 pass success；repeat hit。
  - `deep-24` plain success（`1\n0\n1\n`），三 pass success；repeat hit。
  - `nested-loops` plain success（`6\n`），三 pass **rejected `X11-CLI-OBF-008` / `zero-changed`**（旧 EXE 保持、无新 IR/成功缓存、无身份）。
  - `condition-empty` plain success（空），三 pass **rejected `X11-CLI-OBF-007` / `ir-growth-or-size`**（旧 EXE 保持、无新 IR/成功缓存、无身份）。
- 成功构建断言：stdout/stderr 与 plain/golden 逐字节一致、无辅助 IR 发布、内嵌身份 `aarch64-apple-darwin`/128× 策略/三 pass 配置/core/runtime/manifest 材料/变换计数>0、首次 cache miss→repeat hit 且 EXE SHA/身份一致、重建 IR ≤128× 且 ≤64MiB；墙钟与 `/bin/ps` 50ms 采样 RSS 下界（插件共享 opt 地址空间/共享页重复计/短命工具可能漏采）已记录；无超时/孤儿。
- 材料：compiled manifest 与产品 `macos.json` 不可变字段一致；`xiao-core`/`libxiao_runtime.a` 同 HEAD 隔离构建（`ci.json.materials` SHA：core `4968295f...`、runtime `7570695d...`、manifest `e2fb000e...`）；无生产 Runtime/ABI/协议/工具清单/默认权限/registry/128×/64MiB/300s/1GiB 策略改动；无私钥/大文件入库。
- 未覆盖：完整 macOS 1B 物料/负例矩阵、RTTI/EH/TAPI/CRT 变体、真实 >64MiB 输入/最终 IR、更多 pass/`-O1` 组合、运行期 RSS/吞吐、精确瞬时编译器 RSS、完整 CLI 全集与独立复审/发布签收；不据此关闭 R4 或 23E。
