# Xiao 官方标准库源码

工程期 20C–20M、20O-B1-CLOSE；这里是官方 Xiao 标准库的规范源码根目录。20M 在既有 `text` 与 `path`
模块上增加七项纯 Xiao 接口；接口版本保持 1。`dict` 的动态读写、开放字典查询和方法调用由
20K/20L 接通。

## 职责与边界

- 批次 26 的 [complex](complex.md) 和 [linalg](linalg.md) 是源码树 VM 草案，
  规范身份分别为 `stdlib.complex`、`stdlib.linalg`，接口版本 1，状态 `draft`。
  [设计与验证范围](../docs/DevDocs/26-complex-linalg.md)
- 工程期 26 的 [数据库驱动](db/README.md) 提供 SQLite、PostgreSQL、MySQL 和 Redis 首版草稿。各驱动默认关闭。
- 负责保存官方库源码、模块级 README 和与阶段文档同步的兼容身份记录。
- VM 由工具链专用加载器按固定 `stdlib.` 命名空间提供，不作为普通包写入 `PackageRegistry` 或依赖锁文件；LLVM 将首批纯 Xiao 导入函数静态并入原生入口。
- 随工具链分发的源码根可通过 `XIAO_STDLIB_ROOT` 指向；未设置时使用源码树顶层 `stdlib/`。
- 本目录不放预编译发布对象、`.xar` 字段或普通包配置；预编译对象只允许作为本地构建缓存。
- 每个新增 `.xiao` 模块必须在本目录登记 README、UseDocs、DevDocs 阶段索引和兼容元数据，并由仓库检查器校验路径登记。
- `text` 提供 11 项自由函数：字符扫描、长度、ASCII 大小写、查找/切片/切分，20M 新增
  `trim`、`replace_all`、`repeat`、`upper_ascii`。前后缀判断使用既有接口组合。
- [`unicode`](unicode.md)（26 草稿）单独提供 Unicode 17.0 单标量分类和整串大小写转换。
  显式导入 `std.unicode`，身份 `stdlib.unicode`，标准库接口 1。[教程](../docs/UseDocs/library/unicode.md)
- `path` 提供 `join`、`basename`、`dirname`、`extension` 四项纯文本操作，只识别 `/`，
  保留空末段与重复分隔符，不访问文件系统。
- B1七库共20项已登记verified：[`math`](math.md)六项、[`hex`](hex.md)两项、
  [`base64`](base64.md)两项、[`url`](url.md)两项、[`csv`](csv.md)两项、[`fmt`](fmt.md)三项、
  [`statistics`](statistics.md)三项。公共路径`std.<module>`，固定身份`stdlib.<module>`，接口版本1。
  产品、完整教程与独立黄金由VM及三平台原生O0/O3执行，包含真实导出、移除、归档和普通包隔离。
  固定源码身份的721条F10、生成器20释放与状态提交门禁见[B1-CLOSE](../docs/DevDocs/20o-b1-closeout.md)。
- [`statistics` 浮点扩展](statistics.md)与 B1 使用同一模块；四项 B5 统计保留 `stdlib.statistics.float` 登记，三项浮点归约以 `stdlib.statistics.float.reductions` 登记 `draft`，整数签名沿用 B1。
- [`cmath`](cmath.md) 提供 15 个 `float` 包装。公共路径为 `std.cmath` 与 `stdlib.cmath`，固定身份为 `stdlib.cmath`，标准库接口版本为 1。
  登记和教程为 verified。Windows、Linux 和 macOS 已执行 VM、原生 O0/O3 和删源归档回归。[教程](../docs/UseDocs/library/cmath.md) · [B2-C 证据](../docs/DevDocs/assets/20o-b2-c/entry-20261122-b2-c/README.md)
- [`websocket`](websocket.md) 提供明文 WebSocket 客户端，登记为 `draft`。[本地回环教程](../docs/UseDocs/library/websocket.md) · [兼容记录](../docs/DevDocs/26-websocket-compatibility.md)
- `std.concurrent` 是虚拟原生模块：冻结的 17 项签名位于 `xiao-types/src/concurrency.rs`，
  行为由 VM/TAC 计划和 Runtime 实现提供；不新增 `concurrent.xiao`，不作为普通源码对象
  放入归档。公共接口唯一权威页为 [并发执行与共享句柄](../docs/UseDocs/language/concurrency/README.md)，
  兼容身份沿用工具链标准库接口版本 1，当前 Runtime ABI 为 1.19。
- `dict` 模块提供 `get`、`set`、`remove`、`contains`、`keys`、`values` 六个自由函数，动态缺失键保持
  `X06-RUNTIME-015`，不支持新增键；20L 同时提供八个等价的静态字典方法。
- [`args`](args.md) 提供程序名和参数快照，[`cli`](cli.md) 提供纯 Xiao 参数分组。两项登记为 `planned`。[实施进度](../docs/DevDocs/20o-b3-2-args-cli-implementation-plan.md)

- [`fs`](fs.md) 提供普通宿主模式下的路径操作，登记为 `planned`。[实施进度](../docs/DevDocs/20o-b3-3-fs-implementation-plan.md)
- `std.log` 和 `stdlib.log` 共用规范身份 `stdlib.log`，提供 `write(str level, str message, str target) -> none`。VM 与原生运行共享运行级配额，按记录写入并刷新 stdout，登记为 `planned`。[标准库源码](log.xiao) · [实施进度](../docs/DevDocs/20o-b3-5-log-implementation-plan.md)
- B6 的 Unicode 正则、整块压缩和单实参格式模板使用双导入，新增范围登记为 `planned`。 [正则](regex.md) · [压缩](compression.md) · [格式化](fmt.md) · [B6C 回执](../docs/DevDocs/assets/20o-b6/entry-20261203-b6c/README.md)

- [`yaml`](yaml.xiao) 以纯 Xiao 解析单文档安全子集，复用 `json_value`。显式导入 `std.yaml` 或 `stdlib.yaml`，规范身份 `stdlib.yaml`，接口版本 1，登记为 `draft`。[教程](../docs/UseDocs/library/yaml.md) · [26-YAML 设计与兼容性](../docs/DevDocs/26-yaml.md)

- [`archive`](archive.md) 提供经典 ZIP 与 USTAR 的内存接口和文件接口，登记为 `draft`。 [教程](../docs/UseDocs/library/archive.md)

`stdlib.xiao-standard-library` 的 registry 条目是工具链骨架登记，维持 `draft`；它不适用
`verified` 状态。20C/20M 可交付模块登记在 `stdlib.xiao-standard-library-first-modules`；
B1七库分别使用`stdlib.<module>`条目，CLOSE阶段为verified；code/tests/usedocs指向实际产品、执行夹具和教程。

20M 产品的真实推送为 `04cd163`：维护回归
[41229582341](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/41229582341)
三平台原生作业均通过（各 9/9 候选、8/8 产品场景），完整工作区门禁
[41229582491](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/41229582491)
通过。冻结前的独立探测证据、逐作业链接和退出对账见
[20M](../docs/DevDocs/20m-text-and-path-expansion.md)。本批已关闭；19 发布收口及
11/22 的登记差异仍归各自文档。
