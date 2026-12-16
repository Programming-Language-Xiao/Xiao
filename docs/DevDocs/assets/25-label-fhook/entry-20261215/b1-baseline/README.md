# 无标字节基线

25-3 更新：平台选择明确为 Windows→`windows/`、Linux→`posix/`、macOS→专属 `macos/` 或 `XIAO_25_MACOS_BASELINE_DIR`。macOS 缺基线会失败，禁止回退到 POSIX/Linux 数据；环境变量目录必须包含旧提交捕获的全部六类文件。下文 25-2 中“POSIX 也用于 macOS”是历史方案，已被本规则替代。

基线为 `91fb71a4`，在修改执行代码之前捕获；文件 SHA256 见[清单](../b1-baseline-manifest.json)，过程见[日志](../b1-baseline-capture.log)。包含 plain/table 两组 IR、TAC、编码、xiaoc、xar 与缓存索引。比较测试不提供重新捕获开关，固定源码位置并使用新的 cache_root。两个 *-project 子目录属于当时捕获夹具，保留用于同路径缓存键比较。

25-2 CI 修正：公共 `ir.json/tac.txt/bytecode/xiaoc` 保留原位。原 Windows `.cache-index.pb/.xar` 原字节移至 `windows/`；`posix/` 为 `91fb71a4` 干净 archive 在 WSL/Linux 捕获的基线。POSIX 捕获与比较固定输入为 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao`，与 checkout 路径无关。缓存键包含源码路径，不能直接比较不同路径捕获的键；缓存目录每次使用新目录。两类基线均严格全字节比较，不做字段忽略。POSIX 命名表示统一斜杠路径契约，实际已测 Linux；macOS 仍待 CI，不以 Linux 证据代替。原清单记录的是移动前 Windows 捕获，新增文件摘要见 entry-20261216 的修正 checks。
