# linux-cold

[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。

| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |
|---|---|---|---|---|
| condition-no-else/plain | 5/{'success': 5} | [1.671, 1.721, 3.479] | 82.09 | None/None |
| condition-no-else/fla | 5/{'success': 5} | [32.535, 33.537, 35.346] | 297.13 | 65852/6.768 |
| condition-no-else/bcf | 5/{'success': 5} | [32.281, 32.383, 33.036] | 297.09 | 195886/20.132 |
| condition-no-else/sub | 5/{'success': 5} | [32.129, 32.532, 32.782] | 296.89 | 11753/1.208 |
| condition-no-else/bcf-fla | 5/{'success': 5} | [32.481, 32.732, 33.083] | 298.59 | 596366/61.291 |
| condition-no-else/sub-bcf-fla | 5/{'success': 5} | [31.981, 32.18, 32.78] | 298.49 | 596960/61.353 |
| sub-iterator/plain | 5/{'success': 5} | [1.671, 1.721, 1.771] | 81.7 | None/None |
| sub-iterator/sub-bcf-fla | 5/{'success': 5} | [32.232, 32.383, 33.486] | 301.0 | 1275950/99.466 |
| arithmetic-iterator/plain | 5/{'success': 5} | [1.671, 1.721, 1.771] | 81.87 | None/None |
| arithmetic-iterator/sub-bcf-fla | 5/{'success': 5} | [32.183, 32.329, 33.337] | 307.02 | 2909310/83.555 |
