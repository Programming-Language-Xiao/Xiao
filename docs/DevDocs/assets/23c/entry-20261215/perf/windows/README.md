# windows 23C-3A 原始测量摘要

每格五次独立工作目录/缓存；统计包含拒绝，未过滤失败。RSS 为子进程树同一时刻采样和各 PID 峰值，插件和 opt 同地址空间，不是单独 plugin RSS。不是正式阈值或性能验收。

完整执行：True；冷构建进度 80/80。

| source / O / passes | n | status | wall min/median/max s | sampled tree median/max MiB | IR ratio median/max 含 startup |
|---|---|---|---|---|---|
| control / 0 / plain | 5 | {'success': 5} | [8.091, 8.116, 8.176] | [135.62, 146.34] | N/A plain |
| control / 0 / fla | 5 | {'success': 5} | [29.048, 29.095, 29.172] | [209.09, 209.57] | [9.841, 9.841] |
| control / 0 / bcf | 5 | {'success': 5} | [29.08, 29.215, 29.358] | [209.87, 210.71] | [25.217, 25.217] |
| arithmetic-iterator / 0 / plain | 5 | {'success': 5} | [8.083, 8.109, 8.148] | [139.53, 145.59] | N/A plain |
| arithmetic-iterator / 0 / sub | 5 | {'success': 5} | [28.915, 29.02, 29.064] | [208.46, 208.73] | [1.285, 1.285] |
| arithmetic-iterator / 0 / bcf-fla | 5 | {'rejected': 5} | [19.285, 19.42, 19.482] | [207.0, 207.73] | [77.251, 77.251] |
| arithmetic-iterator / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [19.208, 19.26, 19.387] | [207.02, 208.13] | [77.266, 77.266] |
| sub-iterator / 0 / plain | 5 | {'success': 5} | [8.048, 8.076, 8.201] | [104.62, 149.68] | N/A plain |
| sub-iterator / 0 / sub | 5 | {'success': 5} | [28.916, 29.004, 29.188] | [207.7, 208.14] | [1.24, 1.24] |
| sub-iterator / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [19.138, 19.202, 19.272] | [205.82, 206.87] | [92.294, 92.294] |
| condition / 0 / plain | 5 | {'success': 5} | [8.043, 8.08, 8.145] | [133.35, 146.98] | N/A plain |
| condition / 0 / bcf-fla | 5 | {'rejected': 5} | [19.028, 19.098, 19.191] | [205.15, 206.45] | [58.388, 58.388] |
| condition / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [19.062, 19.087, 19.167] | [206.66, 206.98] | [58.44, 58.44] |
| arithmetic-iterator / 2 / plain | 5 | {'success': 5} | [8.103, 8.133, 8.229] | [108.7, 111.32] | N/A plain |
| arithmetic-iterator / 2 / sub | 5 | {'rejected': 5} | [19.032, 19.116, 19.178] | [206.36, 208.17] | [1.419, 1.419] |
| arithmetic-iterator / 2 / fla | 5 | {'success': 5} | [29.177, 29.289, 29.303] | [208.71, 209.31] | [9.345, 9.345] |

每条原始 argv、材料身份、状态、保护断言、IR/对象/EXE 大小与 SHA、逐函数报告见 summary.json 和各 case/record.json。RSS 原始时序见 rss-samples.jsonl.gz；实际间隔均值/最大值在记录中。原始 wall 只包含 CLI build，从 spawn 前至退出，不含 gzip/反汇编/产物运行。运行时间单次、不预热，非吞吐基线；未采运行峰值内存。

所有工作目录唯一，未命中产品缓存；OS 文件页缓存未清空，不冒称磁盘/OS 冷启动。plain 每格保留 --emit-llvm，其辅助输出 IO 是与 obf 比较的混杂。内部 IR/对象捕获有竞争且增加 IO/CPU，不等于无观察开销的速度；成功 IR reconstructed 摘要应与身份匹配。

plugin RSS 无独立进程，计入 opt。短命 clang/linker 可能漏采，缺失角色不是 0 内存。采样树峰值不是各角色峰值之和，采样值可低于真实瞬时峰值。
