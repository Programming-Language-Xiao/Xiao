# 20O-B3-7I-REBUILD 收口证据重建

在 Windows 从 `a7c8d730` 重建 B3 证据。提交 `74cf2d98` 已将 `time`、`args`、`cli`、`fs`、`env`、`log` 的六项 registry 和六份正式 UseDocs 同批从 `planned` 升至 `verified`。`registry.actual_diff` 对照封存基线仅有这六项状态变更。当前 UseDocs 检查退出 0，诊断为空。[登记评审](registry-review.json) · [本轮 UseDocs 回执](logs/i/registry-candidate.json)

## 审计与判定

`--build`、`--self-test`、`--verify` 均退出 0，自测按预期拒绝 20/20 个变体。三平台性能复算为 612 组、3,060 批通过，缺 0 批。macOS 资源 54 项必测逐例通过，Windows CI 载体 28/28 核对到 COFF `Complete` 与独立链接命令。B1 复算为 20/20 产品入口、18/18 资源、四路双精确入口及 28/28 守卫。[收口矩阵](closeout.json) · [证据总索引](evidence.json)

**B3 已内部收口**，`status=passed`、`b3_internal_closeout_ready=true`。六模块的证据与 registry 状态均为 `verified`。工作区测试第五轮 1,863 项通过、0 项失败、70 项忽略。Clippy、fmt、docs、layout、coverage、UseDocs 和 `git diff --check` 均退出 0。[门禁索引](doc-gates.json) · [原始门禁记录](logs/i/gates.zip) · [审计反例](self-negative-result.json)

## 三项受限交接

| 受限项 | 实际结果与归属 |
| --- | --- |
| 能力预检时机 | 源码 VM 和 `.xiaoc` 在调用时报 `X06-RUNTIME-026`，可捕获，未捕获退出 3。`.xar` 预检报同码、退出 2、零用户事件。统一预检时机由语言与运行入口所有者承接。 |
| 动态间接绑定 | 额外位置参数、未知关键字和重复绑定可被接纳，缺必填项报 `X06-RUNTIME-001`、退出 3。由语言调用绑定所有者裁定拒绝阶段及诊断。 |
| 含并发样本的原生同源对照 | 三平台 VM 有实测，LLVM 原生记录 `Unsupported` 并跳过。三平台同源原生 O0/O3 对照由语言与原生后端所有者承接。 |

三项在矩阵及交接单中均为 `restricted`。[B3-6 签核及补证](../entry-20261130-b3-6/README-E.md)

## B4 交接

JSON 与 TOML 解析后逐字段一致。交接状态为 `passed`，六模块及 registry 状态均为 `verified`，`b4_started=false`。版本实测值为生成器 28、归档索引 1.1、Runtime ABI 1.20、标准库接口 1，模式版本为 1。交接保留原产品及 CI 生产身份，并登记本轮重建基线。[B4 JSON](b4-handoff.json) · [B4 TOML](b4-handoff.toml)

## 失败与重试

本机通过了 B1 守卫的 stderr 比对。首轮三个模式在 UseDocs 回执比对处退出 1。H 批历史试升退出 1 并报六条 `A0-DOCS-002`，本轮检查退出 0。原 `--verify` 引用的 H 批门禁包缺失，已有门禁索引属于 G 批。修复后从本轮 UseDocs 与门禁原始流重算，并按固定 Git 摘要核验 H 批试升原件。[H 批回执](README-H.md) · [复算脚本](audit-d.py)

第二次自测的 COFF map 变体同时改到了共用列表中的限制回执，提前命中限制证据检查。将变体限定到矩阵一格后复跑。反例覆盖缺必测证据的升级、伪造历史试升通过及篡改本轮结果。工作区测试首轮遇到 Windows 检出 CRLF，`args` 教程的 LF 断言退出 101。六份页面恢复为 `HEAD` 的 LF 原始字节后复跑。[审计尝试与首败原始流](logs/i/audit.zip) · [工作区原始门禁记录](logs/i/gates.zip)

工作区第二轮通过 `args` 教程后，载体隔离测试仍写死登记为 `planned`，并发用例另触发 10 秒期限。载体隔离测试现核对登记与教程元数据一致，第三轮该项通过，并发用例再次在 `stdlib/first` 超时。第四轮以 `CARGO_PROFILE_TEST_OPT_LEVEL=2`、两条测试线程和独立缓存复跑全部默认用例，沿用原有超时阈值与调试断言。并发用例通过，`cmath` 的三个用例遇到按进程号和计数命名的临时目录已存在。第五轮沿用优化配置，并为 `TEMP`、`TMP` 和项目缓存分配独立目录，全量通过。[载体测试](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs) · [工作区原始门禁记录](logs/i/gates.zip)

从仓库根执行以下命令。原始归档目录用 `--performance-root`、`--carrier-root`、`--supplement-root` 指定，目录结构见 H 批回执。

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --build
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --self-test
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --verify
```

## 收口 CI 回执

提交 `6158e30a` 的工作区门禁 `46629197902` attempt 1 成功。维护回归 `46629197987`：

| 尝试 | 结果 | 说明 |
| --- | --- | --- |
| 1 | 失败 | macOS `fs/write/2097152/vm` 翻倍比超 3，其余五作业成功 |
| 2 | 失败 | macOS `fs/write/8388608/vm` 中位数 7.0 ms、翻倍比 3.33 超 3，其余五作业成功 |
| 3 | 成功 | 六作业全部成功 |

`fs` 写入在 macOS 上为毫秒级（1 MiB 0.8 ms、8 MiB 7.0 ms），翻倍比在阈值附近随缓存状态抖动。三次尝试两败一中，失败原件（`b3-7f-perf-macOS-46629197987-1/-2`）与通过原件（`-3`）均保留，未覆盖。该不稳定项作为已知风险交 B4，不改冻结阈值。

## 2026-12-02 裁定：fs write 规模序列

`fs write` 的 8 MiB 档多次在 CI 翻倍比超 3：B3 收口 `46629197987` attempt 1（macOS VM 2 MiB 档）、attempt 2（macOS VM 8 MiB，3.33）、B4B `46732634882` attempt 1（Linux VM 8 MiB）、attempt 2（macOS O3 8 MiB）。毫秒级写入在 4→8 MiB 处进入宿主缓存拐点，翻倍比测的是缓存而非写入路径。

中枢裁定：`tools/gates/b3-module-performance.py` 的 fs write 只保留 1→2 MiB 两档（8 MiB 以上受宿主缓存拐点、256/512 KiB 受调度噪声，均不纳入翻倍比判定），组合数由 10 降为 8，作为 B4 阶段的新基线；上述四次失败与 B3 收口 attempt 3 的通过记录原样保留，B3 的旧序列证据标注为 superseded，不删除。
