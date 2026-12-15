# macOS 128× 五次冷构建与 RSS 真机证据：run 49492151195

- HEAD：`557ba067`（23C-3C macOS 性能/RSS 探针步骤）
- 工作流：`OLLVM 23 isolated macOS probe`，手动 dispatch；`macos-arm64`、`product-arm64` 两 job 均 success
- `verdict.json`：`product_complete=true`、`real_opt_faults_complete=true`、`http_complete=true`、`semantics_complete=true`、`perf_complete=true`（均 required）、`all_required_probes_complete=true`、`release_ready=false`、`independent_review=pending`

## 性能结果（6 格 × 5 次独立缓存冷构建 = 30 次，全部 success）

| 语料/配置 | 墙钟中位 (s) | 墙钟最大 (s) | 采样树 RSS 中位 (MiB) | 采样树 RSS 最大 (MiB) | IR 增长 | 最终 IR 字节 |
|---|---:|---:|---:|---:|---:|---:|
| condition-no-else plain | 0.91 | 1.02 | 93.3 | 111.7 | — | — |
| condition-no-else 三 pass | 15.80 | 16.17 | 383.1 | 385.3 | 61.40× | 596,948 |
| sub-iterator plain | 0.94 | 1.00 | 91.8 | 115.5 | — | — |
| sub-iterator 三 pass | 15.85 | 16.36 | 383.6 | 387.0 | 99.53× | 1,275,938 |
| arithmetic-iterator plain | 0.95 | 1.01 | 121.2 | 182.0 | — | — |
| arithmetic-iterator 三 pass | 16.00 | 16.70 | 387.8 | 389.8 | 83.57× | 2,909,298 |

- 全部成功项语义与 plain 逐字一致、cache miss 首次、身份预算策略 `23c-128x-64MiB-300s-1GiB-v1`、逐函数三 pass 计数 >0；增长均 <128×、最终 IR 远低于 64 MiB、墙钟远低于 300 s。
- `/usr/bin/time -l` 最大常驻与采样树 RSS 分别记录并已用固定分配夹具校准单位；采样 50 ms、短命子进程/共享页/轮询误差与观察开销记录在 `perf-128.json` 的 method/calibration 与每 case 原始 `time-l.txt`/`rss-samples.jsonl.gz`。树 RSS 峰值（最大约 390 MiB）是采样下界，不是瞬时硬上界或单编译器 1 GiB 证明。
- 同 run 的 `product.json` 107 条、`http.json` 6 条、`macos-semantics.json` 56 条均 `complete=true`。

## 边界

- 未覆盖：对抗/更深 CFG 的 macOS 性能、运行时 RSS/吞吐/预热、精确瞬时 RSS 证明、>64 MiB 真实拒绝、独立复审、来源/签名与发布签收。`release_ready=false`。
- 本目录证明该 HEAD 的 macOS 30 次冷构建/采样/语义/限额证据；原 50× 历史拒绝记录保持原样，未改写。
