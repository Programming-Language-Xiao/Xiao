# windows-cold

[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。

| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |
|---|---|---|---|---|
| condition-no-else/plain | 5/{'success': 5} | [7.624, 12.696, 12.741] | 53.04 | None/None |
| condition-no-else/fla | 5/{'success': 5} | [44.462, 44.708, 46.337] | 159.89 | 66907/6.262 |
| condition-no-else/bcf | 5/{'success': 5} | [29.363, 44.495, 44.991] | 159.9 | 196941/18.433 |
| condition-no-else/sub | 5/{'success': 5} | [29.542, 44.244, 44.854] | 159.58 | 12808/1.199 |
| condition-no-else/bcf-fla | 5/{'success': 5} | [44.447, 44.587, 44.906] | 161.24 | 597421/55.917 |
| condition-no-else/sub-bcf-fla | 5/{'success': 5} | [44.559, 44.646, 45.107] | 161.01 | 598015/55.973 |
| sub-iterator/plain | 5/{'success': 5} | [12.537, 12.585, 12.611] | 53.12 | None/None |
| sub-iterator/sub-bcf-fla | 5/{'success': 5} | [44.577, 44.78, 45.268] | 162.15 | 1277078/92.294 |
| arithmetic-iterator/plain | 5/{'success': 5} | [7.532, 12.575, 12.624] | 53.74 | None/None |
| arithmetic-iterator/sub-bcf-fla | 5/{'success': 5} | [39.959, 44.932, 45.964] | 165.66 | 2912788/77.266 |
