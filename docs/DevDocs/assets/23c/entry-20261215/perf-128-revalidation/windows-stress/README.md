# windows-stress

[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。

| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |
|---|---|---|---|---|
| wide-4/plain | 1/{'success': 1} | [12.608, 12.608, 12.608] | 44.01 | None/None |
| wide-4/sub-bcf-fla | 1/{'success': 1} | [45.917, 45.917, 45.917] | 164.83 | 2921727/84.582 |
| wide-16/plain | 1/{'success': 1} | [12.577, 12.577, 12.577] | 63.01 | None/None |
| wide-16/sub-bcf-fla | 1/{'rejected': 1} | [34.402, 34.402, 34.402] | 158.17 | 1791965/24.464 |
| wide-64/plain | 1/{'success': 1} | [12.632, 12.632, 12.632] | 54.8 | None/None |
| wide-64/sub-bcf-fla | 1/{'rejected': 1} | [34.457, 34.457, 34.457] | 159.97 | 2005741/8.672 |
| deep-8/plain | 1/{'success': 1} | [12.603, 12.603, 12.603] | 53.73 | None/None |
| deep-8/sub-bcf-fla | 1/{'success': 1} | [46.124, 46.124, 46.124] | 164.72 | 2839302/81.657 |
| deep-24/plain | 1/{'success': 1} | [12.603, 12.603, 12.603] | 43.36 | None/None |
| deep-24/sub-bcf-fla | 1/{'rejected': 1} | [29.355, 29.355, 29.355] | 158.52 | 1756539/28.359 |
| nested-loops/plain | 1/{'success': 1} | [12.614, 12.614, 12.614] | 53.39 | None/None |
| nested-loops/sub-bcf-fla | 1/{'rejected': 1} | [34.163, 34.163, 34.163] | 157.3 | 365851/13.459 |
| condition-empty/plain | 1/{'success': 1} | [12.453, 12.453, 12.453] | 42.95 | None/None |
| condition-empty/sub-bcf-fla | 1/{'rejected': 1} | [34.189, 34.189, 34.189] | 157.4 | 88490/177.691 |
