# B8-0A HTTP 依赖与严格帧接口候选回执

入口为 `17e456fb738a1d731dffd267aa129bcc3eac1a0f`，树为 `1bb4c2080aad5d3f70ad50bf5c3eaf7877c4ef81`。协议、API、限制与能力沿 B8-0 的附条件签收。中枢可先签收 `httparse 1.10.1` 作为唯一 HTTP 入站语法解析依赖的版本与特性候选。完整 HTTP 选型和 B8-1 开工仍阻断。 [冻结契约](../../../20o-b8-0-freeze.md) · [原签收](../entry-20261207-b8-0/signoff.json) · [本批建议](signoff-recommendation.json)

## 候选结果

| 候选 | 公开接口与同步承载 | 建议 |
| --- | --- | --- |
| `httparse 1.10.1` | `ParserConfig` 借用调用方的头字节和头槽，交付字段列表与头结束偏移。`parse_chunk_size` 提供长度及消费字节。同步调用由 Runtime 直接控制。 | 采用 `default-features = false, features = ["std"]`。原始行、策略、限额和消息完整性的接口仍需闭合。 |
| `hyper 1.13.0` + `tokio 1.54.1` | HTTP/1 低层连接在单线程 executor 内能完成普通双角色交换，挂起 future 的 `abort`、join 和析构可观测。公开应用回调已晚于头归一化，服务端回调也可能早于完整正文。 | 拒绝作为 Runtime 入站 framing 权威。 |
| `actix-http 3.22.3` | 有 `LocalSet` 与时钟驱动时两个公开 codec 都能解析普通报文头。无本地 executor 时构造退出 101。块解码与即时交付头部的行为仍需额外控制。 | 拒绝。codec 自带日期定时任务和更大的依赖闭包。 |
| `c-ares 13.1.0` + `c-ares-sys 13.0.0` | 供给包内含原生 `c-ares 1.34.9`。同步调用线程驱动查询、回调、取消和释放。 | DNS 首选验证路径。按 `vendored,build-cmake` 静态链接，补齐原生 CI、宿主接线和供应链复核后再签收。 |

Hyper 原探索锁已经含 Tokio 的 `sync`。本批用 `rt,time,io-util` 跑内存双工传输，合并后仍为 14 个 registry 包。若采用 Tokio 网络驱动还会引入 `net`、mio、socket2 和目标平台依赖。`new_current_thread()` 的异步任务只在调用者推进 executor 时运行，超时或丢弃等待 future 只终止对应 future。连接任务和传输所有权需由调用方收回，`abort` 后需等到析构完成。已启动的 `spawn_blocking` 无法这样撤销，`shutdown_timeout` 只限制等待时间。每个交换的阶段时限、根取消和关闭都须与 B3 统一。两个探针都使用内存流或字节缓冲。启动耗时与二进制大小只代表各自的独立探针。 [Hyper 单线程探针](probe/hyper/src/main.rs) · [Actix codec 探针](probe/actix-http/src/main.rs) · [依赖清单](dependencies.json)

Hyper 的 `rt::Read` 能让适配层先看到输入字节。完整预读和过滤以后再把原报文送回 Hyper 会保留两套入站 framing 判定。`Parts::read_buf` 在结束连接驱动或交出传输时取得，无法作为每次客户端回池前的原始帧契约。`on_informational` 的回调只观察通知，缺少返回拒绝的接口。关闭 keep-alive 和 `pipeline_flush(false)` 也无法弥补这些时机问题。 [Hyper 公开接口](https://github.com/hyperium/hyper/tree/55247767429fb29753f724b467869aa6203db532/src) · [原候选审查](../entry-20261207-b8-0/README.md)

## 严格帧入口与覆盖

| 冻结项 | 本批观察与拒绝边界 | 结果 |
| --- | --- | --- |
| N01 Host | `httparse` 的字段列表在应用映射前保留单项与顺序，适配层可在收齐头部后检查必需、单值、authority 及响应侧出现。Hyper 应用头表到达于解析后。Actix 发行源码在头解析中检查重复 Host 和请求 authority。 | 原件检查及普通输入已证字段可见性。完整拒绝和关闭待测。 |
| N02 CL/TE | Hyper 发行源码的服务端分支会归一同值 CL 并择定 framing，客户端在交付头部前清理同现 CL。Actix 在头解析阶段对重复 CL/TE 返回 `ParseError::Header`，请求侧也在该阶段拒绝两种长度同现。`httparse` 可把借出的原始字段逐项交给单一策略判定。 | 发行源码审查。冻结要求的双向拒绝证据缺失。 |
| N03 行及字段 | `httparse` 默认拒绝若干宽松头选项，仍允许前导空行或 LF 等兼容语法。默认配置收敛不了全部严格字节规则。需要以原始头区间审定 CRLF 和字节合法性，再依赖其字段 token 解析。Hyper 与 Actix 的头级公开对象晚于这些兼容转换。 | 发行源码审查。严格原始行闸门待证。 |
| N04 块及 Trailer | `httparse` 的尺寸 API 正例显示偏移和长度，截断返回 `Partial`。源码接受扩展或若干空白。Hyper 与 Actix 的块状态机会消费扩展，与冻结的精确终止边界存在差异。 | 普通尺寸探针和源码审查。严格尺寸行、终止、声明或实际 Trailer 拒绝待证。 |
| N05 限额 | `httparse` 在 64 个槽的第 65 个普通头返回 `TooManyHeaders`。构造参数仅控制此边界，体、编码体、长度和并发限额由 Runtime 在分配前预约。 | 头数量边界实跑。其余上限和错误优先级待证。 |
| N06 协议与策略 | `httparse` 对普通 HTTP/1.0 交付版本 0，可在判定 framing 前执行版本策略。Hyper 可处理 1xx，并可在读体触发 100。Actix 公开 codec 暴露头后继续推进请求。 | 版本探针及源码审查。1xx、Expect、方法、target 的全部关闭行为待证。 |
| N07 消息边界 | `httparse` 交付头结束偏移，未结束的普通头返回 `Partial`。Hyper 的主体 API 及 `Parts` 的取得时机无法同时证明完整前禁止交付与连接回池。EOF 定界、无体多余字节和截断要求由唯一适配层决定。 | 偏移与头截断实跑。额外字节、明文体截断与读完才发布待证。 |
| N08 出站头 | Hyper 的 `HeaderValue` 在类型构造时拒绝 CRLF 和 NUL，`HeaderName` 拒绝空格。保留名需要 Xiao 的发送前检查。 | 本地构造实跑。保留名、完整参数预检和零写入集成待证。 |
| N09 TLS | B7 `eof` 对缺关闭通知或残缺记录识别 `TLS_FAILED`，已知出错后清空会话。B8 需在尚未发布时映射为 `HTTP_TLS_FAILED`。 | B7 层证据。HTTP 暂存、映射与零发布待证。 |
| N10 地址 | 本地 DNS 夹具返回含禁止地址的混合集合，探针能在拨号前看到两个成员。另用回环 TCP 核对可见的真实 peer 和期望地址是否一致。 | 宿主原语实跑。完整地址策略、池复核和错误映射待证。 |
| N11 能力 | DNS 探针在入口按 `network → clock → crypto` 检查，四个拒绝调用记录零 channel 初始化及零 socket 回调。Linux 的独立拒绝进程未出现网络系统调用。 | 探针分支和 Linux 系统跟踪实跑。产品 ABI、VM、原生、归档和三平台 host 计数待证。 |

每项的冻结错误码、来源、拒绝阶段和待补断言见机器回执。歧义报文的可利用解析差异按发行源码审查。本批执行夹具为普通输入、局部格式负例及传输清理，完整冻结负例执行缺口保留为阻断。 [逐项证据](evidence.json) · [httparse 源码](https://github.com/seanmonstar/httparse/tree/9f29e79f9832dbd0ae5220acb17c1866745bdecd) · [Actix 发行源码](https://github.com/actix/actix-web/tree/afb1aacacd1ac8722813b632458cc2412615f571/actix-http/src/h1)

### 最小职责

1. 读取和预约上限由 Runtime 持有。头区间做严格 CRLF、原始行大小与字符策略校验，成熟解析器解析起始行和字段，借用字段内容直到单值、Host、方法/状态、hop-by-hop 和长度策略完成。入站从同一结果计算一次 framing，正文状态机只推进已有决定。
2. `parse_chunk_size` 负责十六进制值。包装层验证被消费的尺寸行符合冻结子集，计量块数量、物化/编码字节，核对分隔和空 Trailer。发送端选定可物化的唯一长度并做完整参数预检。`httparse` 只有解析接口，冻结约定的依赖定长编码还缺发送侧接口验证。完整消息和尾随缓冲归同一个所有者保留，校验和中断检查结束后才把值交付应用或复用连接。
3. IO 在同一 Runtime 调用线程推进有界接纳、非阻塞就绪、短读写和清退。冻结的 B3 根取消和期限须在等待前后、每个受限工作步和发布前复查。明文与 B7 认证数据后的 HTTP 语法入口相同。TLS 密文按 ≤16,384 字节整片送 B7 `feed_in`，按顺序发送 `take_in` 输出的未写后缀，只从认证队列取明文。`remaining_ms` 参与等待上限。正常关闭推进 `finish → 取待发输出 → eof → destroy`。根取消先丢弃未发布交换并销毁连接，随后交付原根错误。 [B8 约束](../../../20o-b8-0-freeze.md#三客户端与-b7-接线) · [B7 字节传输交接](../../20o-b7/entry-20261205-b7-7b/b8-handoff.json)

## DNS 取消

候选使用手动驱动的 c-ares channel，禁搜索后缀与别名，按当次查询取结果，关闭其查询缓存，探针显式指定数值回环 resolver。`NOSORT` 避免按地址排序时隐式发起探查连接。探针在回环 UDP 对端收到请求后让响应保持静默，先确认 resolver socket 就绪登记和回调 pending。取消试验由测试信号线程唤醒调用线程，期限试验等待到 50 ms 的外部绝对期限。两条路径都观测 `ECANCELLED`，随后销毁 channel，待 socket 退订、回调通道断开后才记录清退。每类五轮，Windows 清退中位数 0.494 ms、最大 14.794 ms，Linux 中位数 0.152 ms、最大 0.253 ms。正例另检查一条地址与 16/17 条记录边界。 [DNS 探针](probe/cares/src/main.rs) · [Windows 原始输出](logs/cares-win-smoke-ninja.log) · [Linux 锁定复跑](logs/linux-locked-probes.zip) · [缺位系统跟踪](logs/cares-linux-denied-strace.log)

Linux 系统跟踪另观测到每次查询套接字在调用线程关闭，唯一的五次线程创建来自五轮探针取消信号。产品接线需用可中断宿主 poll 同时监听 B3 唤醒源与 resolver socket。占最多四个 DNS 配额，无等待队列。首次调用在能力、根控制和配额检查后创建 channel，绝对期限取阶段 2,000 ms、操作及根期限的最短值。先检查根取消与本地期限，再推进事件和使用结果。回调仅暂存地址，最多取第 17 项识别溢出。DNS channel 清理和并发预约归还是提交/拨号前置。固定地址走已冻结的数值路径。还需约束内部 C 缓冲、并发 FD、A/AAAA 合并、TCP fallback、宿主 DNS 配置和迟到响应竞争。探针信号线程仅模拟唤醒源，生产设计由 Runtime 调用线程持续持有 resolver。 [清退系统跟踪](logs/console-raw.zip) · [冻结 DNS 条件](../../../20o-b8-0-freeze.md#三客户端与-b7-接线)

工作线程包裹阻塞 `getaddrinfo` 可提前放弃调用方等待，也可用取消标记禁止结果发布。取消标记无法中止已进入的宿主解析。四个 worker 都卡住时，按原约束必须继续占额，因此用这条路径无法证明有界清退。 [Tokio 阻塞任务语义](https://docs.rs/tokio/1.54.1/tokio/task/fn.spawn_blocking.html)

## Darwin、锁和公告

Windows x64 与 Arch WSL x64 提供本机目标探针，Darwin ARM64 的 HTTP 候选使用 Rust 1.96.0、clang/LLD 22.1.8、macOS 12.3 SDK 交叉链接。当前无 Apple ARM64 原生宿主。CI 计划是在现有 `macos-15` ARM64 lane 校验 `uname -m` 和 `rustc -Vv` host，准备固定 CMake 与 registry 缓存，使用 `run.py` 对四个探针执行 `--locked --offline --release` 并实际运行。上传原始 stdout/stderr、锁/源码/二进制摘要、`otool -L`、runner/SDK/Xcode 和 job/run/attempt 身份。解析器正例、实际 DNS 等待、取消及缺位宿主观测均须在原生 runner 上达成。 [Darwin 交叉日志](logs/darwin-cross.log) · [复跑脚本](probe/run.py) · [现有 macOS 作业](../../../../../.github/workflows/maintenance-regression.yml)

在全新隔离副本中给 `xiao-runtime` 加三目标可选依赖及测试专用 feature。`httparse` 单项没有新增/删除锁包，workspace 与 benchmark 只增加 Runtime 依赖边。关闭测试 feature 时，两份构建图均等于基线。启用时，独立 Runtime 三目标增加 `httparse/std`，全 workspace 与 benchmark 已有的 `httparse` 从无特性合并为 `std`。B7 `ring/std`、`rustls/ring,std`、`webpki-roots` 的生产图须按工具导出核对，`xiao-package` 原路径仍独立存在。 [锁预合并脚本](probe/lock_merge.py) · [特性与锁原件](logs/lock-merge.zip)

静态 c-ares 组合给 workspace 锁增加 14 个包，给 benchmark 锁增加 15 个包。两份锁均无删包或版本替换，benchmark 多保留一份 `syn 2.0.119`。两份锁和三目标图还登记了宿主、构建期和仅锁定平台项。产物使用 Windows 系统网络库和 CRT，Linux 链接系统 C 库，Darwin 的构建脚本声明 `libresolv`。RustSec 固定快照的四份探针锁与六份模拟锁均为零漏洞、零提示。原生 c-ares 1.34.9 另核对上游公告，2026-10-20 发布的公告在 1.34.9 修复。产品候选和发布工件仍需重扫，SEC-001 沿 B7 约束复核。 [依赖清单](dependencies.json) · [供给证据](logs/supply.zip) · [B7 签收](../../20o-b7/entry-20261206-b7-final/signoff.json)

## 复跑与前置

先将锁定 registry 包与索引填入专属 Cargo 缓存。对 c-ares 使用原生 C 编译器和 CMake，Windows 可用已加载 MSVC 环境的 Ninja。以下命令从仓库根执行，两个输出目录应是新目录。Linux 可在只启用回环的网络命名空间内运行 `run.py`，Windows 与 macOS 夹具地址同样固定为数值回环。

```powershell
$entry = 'docs/DevDocs/assets/20o-b8/entry-20261207-b8-0a'
python -B -X utf8 "$entry/probe/run.py" target/b8-0a/cargo target/b8-0a/recheck-target target/b8-0a/recheck-run
python -B -X utf8 "$entry/probe/lock_merge.py" . target/b8-0a/recheck-copy target/b8-0a/cargo target/b8-0a/recheck-merge
python -B -X utf8 "$entry/verify.py"
bun run check:docs
bun run check:usedocs
bun run check:layout
cmd /c git diff --check
```

B8-1 前置为成熟解析接口和单一 framing 适配证据、定长发送接口验证、三平台 DNS/宿主等待与原生 Darwin、双锁/特性及静态链接签收。产品的运行能力及载体、VM/原生教程黄金、独立 HTTP/网络审阅和发布责任人签收仍保留各自闸门。失败尝试及重试结果绑定在本批日志，独立文本日志统一以 LF 交付。 [签收建议](signoff-recommendation.json) · [验证与失败记录](evidence.json) · [控制台原件](logs/console-raw.zip)
