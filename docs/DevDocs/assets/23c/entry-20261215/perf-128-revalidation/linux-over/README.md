# linux-over

[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。

| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |
|---|---|---|---|---|
| condition-empty/plain | 1/{'success': 1} | [3.178, 3.178, 3.178] | 80.48 | None/None |
| condition-empty/sub-bcf-fla | 1/{'rejected': 1} | [18.784, 18.784, 18.784] | 288.66 | 88492/176.279 |
