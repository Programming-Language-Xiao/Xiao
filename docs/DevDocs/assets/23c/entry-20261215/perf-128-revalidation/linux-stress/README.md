# linux-stress

[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。

| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |
|---|---|---|---|---|
| wide-4/plain | 1/{'success': 1} | [1.671, 1.671, 1.671] | 81.96 | None/None |
| wide-4/sub-bcf-fla | 1/{'success': 1} | [32.181, 32.181, 32.181] | 306.5 | 2918754/91.04 |
| wide-16/plain | 1/{'success': 1} | [1.671, 1.671, 1.671] | 79.12 | None/None |
| wide-16/sub-bcf-fla | 1/{'rejected': 1} | [17.78, 17.78, 17.78] | 289.92 | 1786240/26.063 |
| wide-64/plain | 1/{'success': 1} | [1.721, 1.721, 1.721] | 78.98 | None/None |
| wide-64/sub-bcf-fla | 1/{'rejected': 1} | [18.332, 18.332, 18.332] | 290.75 | 1988525/9.154 |
| deep-8/plain | 1/{'success': 1} | [1.672, 1.672, 1.672] | 78.97 | None/None |
| deep-8/sub-bcf-fla | 1/{'success': 1} | [32.634, 32.634, 32.634] | 307.4 | 2835894/88.911 |
| deep-24/plain | 1/{'success': 1} | [1.671, 1.671, 1.671] | 82.16 | None/None |
| deep-24/sub-bcf-fla | 1/{'rejected': 1} | [17.579, 17.579, 17.579] | 289.32 | 1750631/30.715 |
| nested-loops/plain | 1/{'success': 1} | [1.671, 1.671, 1.671] | 79.27 | None/None |
| nested-loops/sub-bcf-fla | 1/{'rejected': 1} | [17.579, 17.579, 17.579] | 288.96 | 363636/14.376 |
