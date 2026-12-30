# 官方库完整教程示例

工程期：20O-B0/20P。D-20 已由星崽确认，本目录存放每库能由 CI 实际执行的完整示例。

26 草稿：[MySQL](db/mysql/README.md) 由受控 TLS 替身运行，不使用外部数据库。

当前七个模块目录中的 probe.xiao 是 B0 探测，不是官方库实现。每库 README 指向其 planned
UseDocs；20o_b1_probe 测试同时检查教程代码与源码一致，并运行 VM/受控原生黄金比较。
维护回归默认与三平台原生均有独立 --exact 执行点，并拒绝零匹配/多匹配/忽略；
对应批量命令跳过这些名字，其他文档/边界测试继续运行，不新增 CI 作业。
逐平台结果及 B1 精确前置见 [B1 草案](../../../docs/DevDocs/20o-b1-freeze-draft.md)，
历史探测见 [B0](../../../docs/DevDocs/20o-b0-baseline-and-b1-draft.md)。

产品批次必须另提供真实导入已冻结接口的完整示例；本批探测不能替代产品移除或归档测试。

FIX-A 在 ../20o-b1/fix-a/ 追加七个边界场景，和本目录七份一起进入同名 VM/native 精确目标；
两条目标各须恰好 1 passed，不以旧七项远端结果替代新场景。

批次 220 的 http/day1.xiao / http/day1.stdout 验证聚合导入下的 text/hash 输出，由 220_day1 专项执行。

26-WEBSOCKET 的 [websocket](websocket/README.md) 由 `26_websocket` 在限时回环对端下执行，核对源码和标准输出。
