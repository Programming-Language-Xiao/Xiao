# linux 23C-3A 原始测量摘要

每格五次独立工作目录/缓存；统计包含拒绝，未过滤失败。RSS 为子进程树同一时刻采样和各 PID 峰值，插件和 opt 同地址空间，不是单独 plugin RSS。不是正式阈值或性能验收。

完整执行：True；冷构建进度 80/80。

| source / O / passes | n | status | wall min/median/max s | sampled tree median/max MiB | IR ratio median/max 含 startup |
|---|---|---|---|---|---|
| control / 0 / plain | 5 | {'success': 5} | [1.621, 1.721, 1.772] | [166.29, 166.57] | N/A plain |
| control / 0 / fla | 5 | {'success': 5} | [32.334, 32.48, 34.087] | [345.81, 345.84] | [10.554, 10.554] |
| control / 0 / bcf | 5 | {'success': 5} | [32.181, 32.382, 32.581] | [346.89, 347.79] | [27.195, 27.195] |
| arithmetic-iterator / 0 / plain | 5 | {'success': 5} | [1.671, 1.721, 1.771] | [165.65, 166.23] | N/A plain |
| arithmetic-iterator / 0 / sub | 5 | {'success': 5} | [32.03, 32.184, 32.43] | [345.89, 346.75] | [1.292, 1.292] |
| arithmetic-iterator / 0 / bcf-fla | 5 | {'rejected': 5} | [17.681, 17.831, 17.879] | [338.68, 339.55] | [83.538, 83.538] |
| arithmetic-iterator / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [17.777, 17.779, 18.13] | [338.72, 339.73] | [83.555, 83.555] |
| sub-iterator / 0 / plain | 5 | {'success': 5} | [1.62, 1.671, 1.771] | [165.44, 165.71] | N/A plain |
| sub-iterator / 0 / sub | 5 | {'success': 5} | [31.978, 32.181, 32.429] | [345.61, 345.89] | [1.249, 1.249] |
| sub-iterator / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [17.63, 17.68, 17.829] | [338.07, 339.28] | [99.466, 99.466] |
| condition / 0 / plain | 5 | {'success': 5} | [1.621, 1.671, 1.671] | [164.56, 165.52] | N/A plain |
| condition / 0 / bcf-fla | 5 | {'rejected': 5} | [17.526, 17.679, 18.329] | [337.85, 338.91] | [64.907, 64.907] |
| condition / 0 / sub-bcf-fla | 5 | {'rejected': 5} | [17.579, 17.782, 17.829] | [338.61, 338.86] | [64.964, 64.964] |
| arithmetic-iterator / 2 / plain | 5 | {'success': 5} | [1.671, 1.721, 1.773] | [165.09, 165.73] | N/A plain |
| arithmetic-iterator / 2 / sub | 5 | {'rejected': 5} | [17.526, 17.68, 17.882] | [338.92, 339.09] | [1.409, 1.409] |
| arithmetic-iterator / 2 / fla | 5 | {'success': 5} | [31.93, 32.078, 32.23] | [346.38, 346.61] | [9.997, 9.997] |

每条原始 argv、材料身份、状态、保护断言、IR/对象/EXE 大小与 SHA、逐函数报告见 summary.json 和各 case/record.json。RSS 原始时序见 rss-samples.jsonl.gz；实际间隔均值/最大值在记录中。原始 wall 只包含 CLI build，从 spawn 前至退出，不含 gzip/反汇编/产物运行。运行时间单次、不预热，非吞吐基线；未采运行峰值内存。

所有工作目录唯一，未命中产品缓存；OS 文件页缓存未清空，不冒称磁盘/OS 冷启动。plain 每格保留 --emit-llvm，其辅助输出 IO 是与 obf 比较的混杂。内部 IR/对象捕获有竞争且增加 IO/CPU，不等于无观察开销的速度；成功 IR reconstructed 摘要应与身份匹配。

plugin RSS 无独立进程，计入 opt。短命 clang/linker 可能漏采，缺失角色不是 0 内存。采样树峰值不是各角色峰值之和，采样值可低于真实瞬时峰值。
