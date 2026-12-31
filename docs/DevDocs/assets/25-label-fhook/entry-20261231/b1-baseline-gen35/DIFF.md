# 生成器 34 → 35 逐文件审计

对照 ABI 1.26 的 18 个冻结文件，逐项查验旧清单的长度与 SHA-256。两个宿主独立捕获。十个公共文件与旧基线逐字节相同，两平台的同名 XAR 逐字节一致。 [旧清单](../../entry-20261230/b1-baseline-abi126/manifest.json) · [新清单](manifest.json)

| 路径 | 旧 → 新字节数 | 差异 |
| --- | ---: | --- |
| `plain-project/main.xiao` | 49 → 49 | 字节相同 |
| `plain.bytecode` | 618 → 618 | 字节相同 |
| `plain.ir.json` | 5623 → 5623 | 字节相同 |
| `plain.tac.txt` | 5701 → 5701 | 字节相同 |
| `plain.xiaoc` | 1860 → 1860 | 字节相同 |
| `posix/plain.cache-index.pb` | 162 → 162 | `request_key` 与 `codegen_version` 34 → 35 |
| `posix/plain.xar` | 1489 → 1489 | `generator_version` 34 → 35（偏移 281），索引 CRC32 `7613a1cb → 0114915d`（本地头偏移 14，中央目录偏移 1275） |
| `posix/table.cache-index.pb` | 162 → 162 | `request_key` 与 `codegen_version` 34 → 35 |
| `posix/table.xar` | 1722 → 1722 | `generator_version` 34 → 35（偏移 281），索引 CRC32 `14a454f3 → 63a36465`（本地头偏移 14，中央目录偏移 1508） |
| `table-project/main.xiao` | 57 → 57 | 字节相同 |
| `table.bytecode` | 1157 → 1157 | 字节相同 |
| `table.ir.json` | 7385 → 7385 | 字节相同 |
| `table.tac.txt` | 8678 → 8678 | 字节相同 |
| `table.xiaoc` | 2508 → 2508 | 字节相同 |
| `windows/plain.cache-index.pb` | 162 → 162 | `request_key` 与 `codegen_version` 34 → 35 |
| `windows/plain.xar` | 1489 → 1489 | `generator_version` 34 → 35（偏移 281），索引 CRC32 `7613a1cb → 0114915d`（本地头偏移 14，中央目录偏移 1275） |
| `windows/table.cache-index.pb` | 162 → 162 | `request_key` 与 `codegen_version` 34 → 35 |
| `windows/table.xar` | 1722 → 1722 | `generator_version` 34 → 35（偏移 281），索引 CRC32 `14a454f3 → 63a36465`（本地头偏移 14，中央目录偏移 1508） |

缓存索引 protobuf 的外层字段标记、长度及记录之外的值保持原字节。嵌入记录只变更字段 1 请求键与字段 6 生成器版本。对象种类、摘要、目标、优化级别和长度均保持原字节。同一平台在同一源码路径捕获的四条记录如下。

| 平台和夹具 | 旧请求键 | 新请求键 |
| --- | --- | --- |
| `posix/plain` | `326e0c4d59a7afa15629c208e7ac57e96dbfa75cf81101b3b38c8970e03f661b` | `a139b12fa650d6dded4ba9a0bc1834667c96d484ace9169c7691ef4d1d236b53` |
| `posix/table` | `f88547a0127c334bf0f1851d9cd0232eb934dc41a909b202a28f182873ab89a4` | `1606021abacd8bd5cfa349029fb0f673b006763b2c354defe4a606a20a1e1258` |
| `windows/plain` | `f821e23676532f31a0c645dce7d3708f78c297df212d502507b435e6b9da5af2` | `8acf3b1db71cafcf125b31762791ad19896d0e99a828b8d79b2e2cb99fe4df06` |
| `windows/table` | `4476a401be2d98d3af3d661482db0b6d55aaaf183d9954c38d7ef237af641797` | `87e2e9c7390837cc29f678155813e4afc4486f887c584b1b8fa7bc7988c263c6` |

XAR 的 `META-INF/xiao/index.pb` 以 Store 承载。对比全部 protobuf 字段，只有字段 17 改为 35。在旧 XAR 的副本上只替换该字节及本地头、中央目录中的索引 CRC32，结果与新捕获逐字节相同。所有成员的 CRC32 均通过。两份嵌入的 `.xiaoc` 分别为 2,028 和 2,684 字节，各自与旧 XAR 及新缓存对象逐字节相同，SHA-256 匹配对象路径和缓存记录。
