# windows 128×实际验证

只使用星崽2026-12-15书面批准的候选限额；不授权发布。原始case、CLI/运行日志、IR gzip、RSS时序、机器码和身份在measured/；缓存闭环在cache/；quick与构建/回归日志在本目录。

复用3A measure.py的provenance.budgets和thresholds_approved为旧脚本固定历史标签（50×/false），不是本轮执行策略；本轮以批准记录、新核心身份budget_policy、opt显式参数及代码为准。原测量摘要不篡改，避免将历史脚本标签冒充实参。

| case | status/code | counts | wall s | final IR bytes/ratio | tree RSS MiB |
|---|---|---|---|---|---|
| search-condition-no-else-O0-plain-1 | success/None | None | 19.062 | None/None | 112.21 |
| search-condition-no-else-O0-sub-bcf-fla-1 | success/None | {'sub': 1, 'bcf': 17, 'fla': 1} | 29.82 | 598015/55.973 | 208.84 |
| search-sub-iterator-O0-plain-1 | success/None | None | 8.154 | None/None | 113.03 |
| search-sub-iterator-O0-sub-bcf-fla-1 | success/None | {'sub': 1, 'bcf': 31, 'fla': 1} | 30.4 | 1277078/92.294 | 209.56 |
| search-arithmetic-iterator-O0-plain-1 | success/None | None | 8.35 | None/None | 133.3 |
| search-arithmetic-iterator-O0-sub-bcf-fla-1 | success/None | {'sub': 1, 'bcf': 63, 'fla': 2} | 30.362 | 2912788/77.266 | 213.84 |
| search-control-O0-plain-1 | success/None | None | 8.23 | None/None | 120.9 |
| search-control-O0-sub-bcf-fla-1 | rejected/X11-CLI-OBF-008 | None | 19.248 | 2186839/96.37 | 206.07 |
| search-condition-no-else-O1-plain-1 | success/None | None | 8.149 | None/None | 136.14 |
| search-condition-no-else-O1-sub-bcf-fla-1 | rejected/X11-CLI-OBF-008 | None | 19.226 | 516217/48.317 | 205.77 |

测量为20ms请求轮询（实际间隔见record）；Windows工作集/Linux /proc RSS，插件与opt同地址空间，树求和共享页重复、短命进程可能漏采，不能证明瞬时硬RSS。单次wall含CLI全部开销，非5次性能验收。成功final IR摘要重建与正式身份匹配，未把gzip大小当IR。

检查状态：`{"cache-check.command.json": "success", "clippy.command.json": "success", "core-build.command.json": "success", "fmt.command.json": "success", "quick.command.json": "success", "rust-libraries.command.json": "success", "ts-tests-environment-retry.command.json": "failed", "ts-tests.command.json": "failed", "ts-typecheck.command.json": "success"}`。quick为{'complete': True, 'records': 17}。macOS本轮未运行。

超128×或64MiB的产品边界由长度级单测验证；本轮没有声称构造了超界真实CLI成功后拒绝语料。control/O1的OBF-008仍原样保留，128×不绕过效果检查。
