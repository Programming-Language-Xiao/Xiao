# 无标字节基线

基线为 `91fb71a4`，在修改执行代码之前捕获；文件 SHA256 见[清单](../b1-baseline-manifest.json)，过程见[日志](../b1-baseline-capture.log)。包含 plain/table 两组 IR、TAC、编码、xiaoc、xar 与缓存索引。比较测试不提供重新捕获开关，固定源码位置并使用新的 cache_root。两个 *-project 子目录属于当时捕获夹具，保留用于同路径缓存键比较。
