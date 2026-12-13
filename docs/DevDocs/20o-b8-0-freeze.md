# 20O-B8-0. HTTP/1.1 探测与冻结

**冻结候选待中枢签收。** 入口为 PR #8 合入后的 `df03fe0a4e9c89c2b2dac6394abc4cec449ae3ed`。B2-C 公共收口绑定 `e79fab3c`，B3 内部收口复算基线为 `a7c8d730`，B7 发布签收绑定 `743aa4ea`。本批授权范围为探测、契约和审阅计划。候选依赖进入产品前须满足 §八。 [B8 规划](20o-b8-http-plan.md) · [B2-C 收口](20o-b2-c-final-closeout-plan.md) · [B3 收口](20o-b3-7-closeout-plan.md) · [B7 最终签收](assets/20o-b7/entry-20261206-b7-final/signoff.json) · [B8-0 回执](assets/20o-b8/entry-20261207-b8-0/README.md)

## 一、威胁模型

| 威胁 | 冻结控制与剩余边界 |
| --- | --- |
| 恶意服务端、客户端及主动网络对手 | 对端可操纵顺序、状态、头、正文和连接时序。HTTPS 客户端只交付通过 B7 认证的应用数据。明文 HTTP 的端点身份、内容和时序均可受网络对手影响。 |
| 不可信 URL、路由、头、正文 | URL 与服务器 target 走同一套路径约束，字段及发送方 framing 在写入前完整验证。应用负责认证、授权、业务数据解释及凭据来源。 |
| 解析差异、请求走私、响应错绑 | 仅允许一套 framing 判定，原始边界证据先于依赖归一化和应用发布。每条连接至多一个未完成交换。存在歧义时销毁连接，丢弃暂存。发布范围为直连 origin，代理和多跳解析链后置。 |
| 超大输入、慢速发送及连接洪泛 | 容量在读入、复制、分配及排队前预约。限额、进度窗、绝对期限和清退共同收敛 CPU、内存、连接和队列占用。 |
| DNS 变化、rebind、应用层 SSRF | 每次请求绑定有界解析结果和实际 peer，池复用重新核对地址。network 授权调用方访问本机及指定的私有、链路本地单播目标。接收不可信 URL 的应用负责目标授权和网络出口隔离，HTTP 库提供地址一致性及有限的地址类别拒绝。 |
| 跳转循环、凭据扩散及重放 | 3xx 原样作为响应，跳数与自动重试次数均为 0。调用方主动发起新请求时自行授权目的地和凭据。 |
| 取消、期限和关闭竞争 | 从入场到发布均共享运行控制和绝对期限。中断后无未完成值发布、无池归还，额度和资源都可追踪回收。已写到对端的字节无法回收。 |

可信输入包括绑定身份的 Runtime、OS 网络/时钟、B7 根快照和经复审的静态依赖。宿主失陷、公有 CA 误签、B7 未覆盖的实时撤销、应用自行转发数据及外部拥塞保留为风险边界。 [B7 TLS 与信任](20o-b7-0-freeze.md#六tls-客户端和字节传输)

## 二、HTTP 子集和拒绝条件

版本限定 HTTP/1.1。语义取 RFC 9110（2022 年 6 月），消息语法和 framing 取 RFC 9112（2022 年 6 月）。目标的字符语义取 RFC 3986（2005 年 1 月），下表约束优先。 [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) · [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112) · [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986)

| 项 | 规则 |
| --- | --- |
| 起始行 | 只接受严格 CRLF 的 HTTP/1.1，单 SP 分隔。服务端只接受 origin-form（路径含可选原始查询）。响应状态为恰好三位 ASCII 数字 200～599。reason phrase 至多 1,024 字节，允许 SP/HTAB/可见 ASCII，接收后丢弃。发送端使用库的固定 reason phrase。 |
| 方法与正文 | 大小写敏感白名单 `GET HEAD POST PUT PATCH DELETE OPTIONS`。仅 POST、PUT、PATCH 可携带非空请求体。空体允许无 framing 或显式 CL=0，接收零长度 chunked 时仍须验证完整结束符。CONNECT、TRACE、Upgrade、隧道、`OPTIONS *` 和其他 target 形式关闭连接。 |
| 状态与正文 | 全部 1xx（含 100、101）与任意 Expect 字段均拒绝，禁发自动 100。HEAD 和 304 接受单个合法的元数据 CL（受正文上限约束），204 拒绝任意 CL。205 可省略 CL 或使用 CL=0。四类回复均为空体、禁 TE。发送方仅为 205 设置 CL=0，其余三类省略长度。 |
| 字段语法 | 起始行及各字段严格 CRLF，禁前导空行、裸 CR/LF、obs-fold、冒号前空白及非法 token 名。值允许可见 ASCII、SP 和 HTAB，去除两端 OWS。拒绝其他控制字符、obs-text 和上限溢出。发送方按同一约束逐字段验证。 |
| Host 与重复字段 | HTTP/1.1 请求必须恰有一个有效 Host，响应上的 Host 拒绝。服务端只校验该 authority，不用它寻址、路由或授权。Host、CL、TE、Connection、Keep-Alive、Content-Type、Authorization、Cookie 在允许出现的一侧均为单值字段。其余重复字段逐项保留，同名值顺序不变，返回按小写字段名 ASCII 排序且同名项相邻。多条 Set-Cookie 独立交付。 |
| hop-by-hop | 只接收单值 Connection，值为独立的 `close` 或 `keep-alive`，大小写不敏感。Keep-Alive 只计入限额并丢弃。拒绝 Connection 指名扩展字段，以及 TE、Trailer、Upgrade、Proxy-Connection、Proxy-Authenticate、Proxy-Authorization、Expect。Host、Connection、Keep-Alive、Content-Length、Transfer-Encoding 由适配层拥有，业务头禁止提供这些名字。受控字段从输出头数组移除。 |
| Content-Length（CL） | 外围 OWS 后为 `0` 或首位非零的十进制 ASCII 数字。重复值（含相同值）、合并列表、符号及 CL 与 TE 同现一律拒绝。超过额度的合法数值按超限处理，安全地判定且不发生整数环绕。精确读完声明字节才形成消息。 |
| Transfer-Encoding（TE）与 Trailer | 仅允许单个 `Transfer-Encoding` 字段，外围 OWS 后值须为单独的 `chunked`（大小写不敏感）。块长度为 1～8 个十六进制数字，数值增量有界。每个大小行及块数据结束均须严格 CRLF。禁尺寸行空白和块扩展。末块须为单个零并紧跟空 trailer 段。任何 trailer 字段（含未声明的）均拒绝。 |
| framing 与发送 | 请求无 CL/TE 时正文为空。除无体状态及 HEAD 外，响应须有明确 CL 或 chunked。关闭定界响应后置。业务方给出的发送体已物化，由依赖按长度编码，允许有体的请求/响应生成唯一 CL（含 0）。Content-Encoding 作为端到端元数据传递，输出原始编码字节。 |
| 消息边界 | 应用请求和响应均在完整解析后一次发布。服务端每连接只处理一条请求，回复后关闭。客户端一次只发一条，只有严格完成且无已读多余字节的连接可回池。发现已读的意外尾随字节时拒绝当前未发布交换，关闭且释放。系统缓冲区中尚未读取的后续数据一律不得驱动服务端第二次分派。 |

**拒绝验收。** 头部或 framing 异常禁止分派处理器、返回部分响应及连接复用，服务端直接关闭该连接。当前 `server_next` 返回该交换的固定错误，监听器可继续服务。出站非法应用头在任何 HTTP 字节上网前拒绝。测试用闭合条件描述负例，后续证据使用本地隔离对端。 [机器规则](assets/20o-b8/entry-20261207-b8-0/freeze.json)

| 负例 | 预期 |
| --- | --- |
| 两条 Host、缺 Host、非法 authority，或两条 CL（相同、不同、列表），或 TE 和 CL 同现（两种顺序） | `HTTP_PROTOCOL`，零应用交付，关闭。 |
| 裸 LF/CR、前导空行、obs-fold、字段名空白或非 token、字段值控制字符 | 入站 `HTTP_PROTOCOL`。出站 CRLF 注入及保留头冲突报 `HTTP_INVALID_INPUT`，零 HTTP 写入。 |
| 块大小非十六进制、溢出、数据少于声明、分隔缺字节、末块不完整、块扩展、真实/声明的 trailer | 语法/完整性失败报 `HTTP_PROTOCOL`。数值或总量越上限报 `HTTP_LIMIT_EXCEEDED`。均关闭。 |
| 1xx、Expect、旧协议、Upgrade、CONNECT、TRACE、非白名单方法、提前的可见第二条消息 | 策略拒绝 `HTTP_UNSUPPORTED`，提前混入的额外字节报 `HTTP_PROTOCOL`。无协议切换或自动临时响应。 |
| 无体消息后有可见正文、缺少响应长度且靠关连接、意外 EOF | `HTTP_PROTOCOL`。TLS 发现在交付前截断的场合报 `HTTP_TLS_FAILED`。 |

## 三、客户端与 B7 接线

1. `request` 接收精确小写 `http://`，`request_tls` 接收 `https://`。URL 必须为 ASCII 绝对 URI，authority 非空。拒绝 userinfo、fragment、反斜线、authority 百分号、空端口、前导零端口和范围外端口，默认端口分别为 80、443。空路径生成 `/`。生成 Host 使用归一主机及非默认端口。
2. DNS 名采用 B7 的 ASCII 点分规则，小写后作 origin、Host、DNS 及 TLS SAN/SNI 的同一身份。拒绝 Unicode、`xn--`、尾点和空标签。明文允许规范四段十进制 IPv4 或带方括号的 IPv6 字面量。IPv6 按 RFC 5952 规范化，禁止 zone 和 mapped 字面量。HTTPS 仅接受 B7 支持的 DNS 名。 [B7 名称策略](20o-b7-0-freeze.md#六tls-客户端和字节传输) · [RFC 5952](https://www.rfc-editor.org/rfc/rfc5952)
3. 路径与查询使用 RFC 3986 字符集合，每个 `%` 必带两位十六进制，拒绝编码的 NUL、ASCII 控制字符和 DEL。路径按段解码一次，拒绝编码斜线、反斜线、解码后的百分号、整段 `.` / `..` 与非法 UTF-8。保留重复斜线、末尾斜线及原始 target。查询保留原字节及 `+`，不作表单解码或路由。拒绝不会改写后再尝试。
4. 允许 loopback、RFC 1918/ULA、IPv4 link-local 及其他可路由单播。拒绝 unspecified、multicast、IPv4 全 1 广播及 IPv6 link-local（本批无作用域参数）。DNS 返回的映射地址先归一到 IPv4。得到任一禁止地址整次拒绝。网络设备对定向广播的路由策略由部署控制。
5. 每个 DNS 名请求只接受一份当次结果（含池复用），禁 DNS 搜索后缀。解析器向适配层提交最多 16 个地址记录，超出直接拒绝，再做去重和地址策略判定。在同一连接阶段预算最多顺序试两个地址。仅 TCP 未建立时可试下一个。连接输入为核准的数值地址，拨号完成核对实际 peer 地址和端口，池 checkout 时对照当前集合。固定字面量跳过 DNS。应用对任意输入的域名、目的地址和出站连接实施自己的授权策略。
6. 连接池归属同一 Runtime 请求及 `HttpClient`。键为 `(scheme, canonical_host, effective_port, connected_ip, TLS 策略/根版本, ALPN, 客户端身份)`，明文相关 TLS 项固定为空，本批无 mTLS。禁止把某一 origin 的凭据或认证状态保存为连接属性。未完整、超时、被取消、意外有数据、端点不再匹配或余量用尽的连接销毁。没有连接级隐式认证或重放。
7. 所有 3xx 返回状态和已验证的头/体，Location 不解释、不取下一跳。跳转、重放和自动请求重试计数为零。公共调用可显式提交 Authorization 或 Cookie，作用域仅该次原始 origin。无环境代理、代理字段、Cookie jar、自动解压或隐式降级。明文和 HTTPS 调用均完整物化后交付。
8. HTTPS 只通过 B7 TLS 1.3 客户端。先验网络、时钟、取熵位，随后依既有根和 DNS SAN/SNI 验证，精确协商 `http/1.1`。TCP 密文顺序以 ≤16,384 字节送 `feed`，仅推进完整接纳片段。短写只续送未发送后缀，认证后才取应用数据。B7 会话绝对期限从创建起算，取当前 HTTP 操作剩余预算与池连接寿命较短者，池复用不续期。过期、背压且无法排空或校验失败销毁会话。按 B7 `finish`、`take_output`、`eof`、`destroy` 顺序限时清退。已知对端关闭且结果未发布时须通过关闭通知与完整性检查。已发布后发现连接故障则销毁并禁止后续复用。 [B7 字节传输交接](assets/20o-b7/entry-20261205-b7-7b/b8-handoff.json)
9. 涉及 DNS 的宿主适配需要在三平台证明取消信号抵达实际等待、没有迟到的拨号或交付，回收后才归还预约。解析器须受既定线程/任务和期限约束，禁止用无限等待的阻塞解析或逐次起后台线程来掩盖取消。适配及最低可用版本待 B8-1 证明。

## 四、服务端和关闭

- `server_listen("", port)` 只监听 `127.0.0.1`。`::1` 或其他地址须显式传数值 IP，通配地址 `0.0.0.0` 与 `::` 代表显式对外监听，IPv6 socket 设置仅 IPv6。统一先查 network。端口为 0～65535，0 由系统选择并保存在句柄。普通及通配重复 bind 按实际地址族和平台报告占用，禁止端口共享，Windows 按独占绑定语义测试。
- `server_next` 在调用线程有界轮询监听器及部分接收连接，选择最先读成的一个请求交给调用方，同一监听器同时至多交付一个。调用方可用 `def handle(HttpRequest request) -> none` 作为处理器，按方法和 `request_path` 精确匹配，自行发 404。库不调用回调、自动匹配、折叠路径或自动跟随 3xx。 `request_target` 返回含查询的原始 ASCII 字符串，`request_path` 返回一次解码的 UTF-8 路径。
- 单连接单请求，服务端回复均声明 Connection: close。没有应用请求就绪队列。部分读取在调用方处理时不会后台推进，返回入口即按旧期限清退过期资源。第一个字节到达后，请求总期限贯穿解析、调用方处理器及完整回复。处理期间在现有 Runtime 检查点观察交换期限和运行控制，处理器的不可抢占宿主段按 B3 边界验收，禁止到期后的发布或写入。
- `server_reply` 成功提交或开始写入后失败，均消费该请求并关闭连接。开始写入前的应用参数错误可在原交换期限内修正，也可用 `server_discard` 消费交换并断开。
- 关闭从 open 单向进入 draining，再进入 closed。停止 accept 或借出连接，取消未分派的工作并关闭空闲连接。正常关闭由所属线程发起，已返回给同一线程且未回复的交换没有并发处理者，直接取消。受控宿主的有序停机只允许已在运行的交换在原期限、根期限和 2 秒 drain 的最小值内完成。超时关闭 socket、丢弃暂存并释放预约。根取消立即停止应用收发，清理优先完成后交付根身份。不得创建隐含执行器、后台线程或无界任务。
- 明文服务端属于本批冻结范围。B7 的发布签收仅覆盖 TLS 客户端，服务端 TLS 接线待 B7 独立批补齐服务端角色、证书/私钥配置、能力、关闭和审阅。B8 生产端点无 TLS 终止、代理转发或自动明文回退入口。 [B7 收口范围](20o-b7-closeout.md#验收裁定)

## 五、候选 API、所有权与能力

双路径为 `std.http` 与 `stdlib.http`，全参数必填。头为 `[[str]]`，每行恰为两项 `[name, value]`。字节为 `[int]`，逐项限制 0～255。参数只借读，输出字符串和数组由调用方独立持有。方法、路径和状态的访问依下表，输入无隐式编码或类型转换。

| 编号 | 签名（模块为 http） | 效果与能力 | 返回或消费 |
| ---: | --- | --- | --- |
| 160 | `client_open() -> HttpClient` | 预约池句柄，无宿主效果 | 空池 |
| 161 | `request(HttpClient client, str method, str url, [[str]] headers, [int] body, int timeout_ms) -> HttpResponse` | DNS、TCP、读写、分配，network | 完整明文响应 |
| 162 | `request_tls(HttpClient client, str method, str url, [[str]] headers, [int] body, int timeout_ms) -> HttpResponse` | 同上及 B7 取时/系统熵，network → clock → crypto | 完整认证响应 |
| 163 | `client_close(HttpClient client) -> none` | 排空受控传输、关闭，network | 消费池，已物化响应可独立存活 |
| 164 | `response_status(HttpResponse response) -> int` | 读本地值，无 | 状态 |
| 165 | `response_headers(HttpResponse response) -> [[str]]` | 有界复制，无 | 交付头副本 |
| 166 | `response_body(HttpResponse response) -> [int]` | 有界复制，无 | 交付正文副本 |
| 167 | `response_close(HttpResponse response) -> none` | 归还物化额度，无 | 消费响应 |
| 168 | `server_listen(str address, int port) -> HttpServer` | 建 socket、bind、listen，network | 监听句柄 |
| 169 | `server_port(HttpServer server) -> int` | 读已存端口，无 | 实际端口，无额外宿主查询 |
| 170 | `server_next(HttpServer server, int timeout_ms) -> HttpRequest` | accept、读、轮询、分配，network | 完整请求与单次回复权 |
| 171 | `request_method(HttpRequest request) -> str` | 有界复制，无 | 原始白名单方法 |
| 172 | `request_target(HttpRequest request) -> str` | 有界复制，无 | 原始 target |
| 173 | `request_path(HttpRequest request) -> str` | 有界复制，无 | 解码路径 |
| 174 | `request_headers(HttpRequest request) -> [[str]]` | 有界复制，无 | 交付头副本 |
| 175 | `request_body(HttpRequest request) -> [int]` | 有界复制，无 | 交付正文副本 |
| 176 | `server_reply(HttpRequest request, int status, [[str]] headers, [int] body) -> none` | 序列化、写、关闭，network | 发送或写入失败后消费 |
| 177 | `server_discard(HttpRequest request) -> none` | 断开、释放，network | 消费请求 |
| 178 | `server_close(HttpServer server) -> none` | 关闭监听和 drain，network | 消费监听器及其未发请求 |

四种句柄沿 B7 的进程实例、请求、线程和代际所有权。赋值只产生同身份别名，消费使普通访问全部失效。允许作为所属线程局部变量、参数或返回值。禁止放入容器、全局、闭包、序列化、XCON、跨线程/请求以及比较、哈希或反射。close/discard 在同一有效所属上下文内幂等，清理后再交付根中断。Runtime 请求退出强制清理全部资源。只允许所属运行清理既有资源，禁止从关闭路径取得新授权。一个返回值必须经过全部预算、上限及后置检查才赋给输出槽，失败后调用方输入和旧输出槽保持原值。发送失败不保证对端未收到数据。

**能力顺序。** `network` 位 3（`0x008`）在 DNS、创建套接字、bind/listen、实际端口读取、connect、accept、配置 socket、poll、读写或 TLS 传输前检查。HTTPS 入口随后检查 clock 位 1、crypto 位 8，B7 明示两位检查保持原序。池内 TLS 清理只访问原有会话，创建时的不可变授权继续适用。明文内部期限使用 B3 运行控制单调时钟，用户未通过该 API 访问时钟值。能力上下文、默认 `0x7f`、已知 `0x1ff` 沿 20D。直接入口测试至少覆盖 0、`0x008`、`0x00a`、`0x10a`，缺位报告 `X06-RUNTIME-026`。用 resolver、socket、poll、传输和熵计数验证能力检查前均为零，再加真实 OS 观测。 [20D](20d-capability-context.md#b7-修订2026-12-04) · [B3 time](20o-b3-1-time-implementation-plan.md)

归档字段 16 的 `required_capabilities` 取打包器可达真实调用效果的并集，纯访问无网络位，明文为 `0x008`，TLS 请求为 `0x10a`，与其他模块/输出实际位相加。两个请求入口分开处理，静态分析不能排除的间接调用按可达能力并集预检。受控原生与 `.xar` 在模块初始化前检查同一需求，漏报/错报和越界掩码按现有载体拒绝边界验收。VM 与直接 ABI 还在调用点做强制检查。

## 六、资源、错误和日志

下表均含边界值，字节值以 KiB/MiB（1024 进制）计。目标分配、连接和许可计数先预约，失败退还。未分配的逻辑字节不得被用于绕过实际分配计费。测试分别记录 HTTP 堆、已发布用户数组、TLS 堆和内核 socket 资源。

| 维度 | 候选上限 |
| --- | --- |
| URI / target、起始行、头 | URL 与 target 各 4,096 字节。起始行（含 CRLF）8,192 字节。头合计 16,384 字节含起始行和最终 CRLF，单字段行 4,096 字节含 CRLF，最多 64 字段。按原始及生成的 wire 字节分别计。 |
| 正文及 chunk | 每消息物化 262,144 字节，最多 1,024 个非零块，编码正文最多 294,912 字节。按收发方向独立计费。读、写、复制最多 16,384 字节一步，数组每 1,024 项复查，纯字节循环每 4,096 字节复查。 |
| 在途头和体 | 每方向每连接 16 KiB 头和 256 KiB 物化体。每客户端规范主机 / 服务端 peer IP 以 4 条连接计，至多 64 KiB 头和 1 MiB 体。每进程以 48 条活跃交换计，至多 768 KiB 头和 12 MiB 体，且共用进程内存预算。已完整响应由保留句柄和总内存上限计费。 |
| 全局句柄与并发 | 进程至多 16 client、8 listener、64 个网络 socket（含监听、连接中及空闲），client 活跃交换 16、server 已接入连接 32。每 listener 8 连接、1 个已交付请求，应用就绪队列 0，listen backlog 请求值 16。每 client 活跃请求 1，已物化响应按 Runtime 请求至多 8、进程至多 32。每个 peer IP 的服务端已连接数 ≤4。 |
| Client 池与 DNS | 每规范主机总连接 4、空闲 2，跨 scheme、端口、池共享计数，全进程空闲 8。每连接最多 16 次完整交换，空闲 ≤5,000 ms、从 TCP 建立起 ≤30,000 ms，且受 B7 剩余时限约束。排队 0。并发 DNS ≤4，每请求 ≤16 个地址记录、≤2 次顺序 TCP 尝试。 |
| 速率 | 固定全进程 B3 单调 1,000 ms 窗，以进程时钟原点划窗。client 每进程 128 次入场、每规范主机 32 次（跨 scheme 和端口）。server 每进程 128 次接纳、每规范 peer IP 16 次（端口忽略）。在入场/accept 时记账，失败也计。每方向共享 128 个键槽，已过窗的先回收，满时拒绝新键。 |
| 总内存 | HTTP 私有及暂存分配含依赖缓冲、在建输出、结果和索引的增量每 Runtime 请求 16 MiB、进程 128 MiB。发布后归 B3 用户值预算，保留的底层响应算 HTTP 预算。B7 保护预算独立适用。内核队列和 FD 以并发上限约束，并以实测单连接 socket buffer 合计 ≤512 KiB 验收。 |
| Client 期限 | `timeout_ms` 为 1～30,000，从调用入口计。DNS 2,000、连接阶段 3,000、TLS 握手 5,000、写入 5,000、响应头 3,000、响应体 10,000 ms。单次请求没有后续跳，阶段不得重置总预算。 |
| Server 期限 | `server_next` 的总预算 1～30,000 ms，沿到 `server_reply`。接纳到首字节 ≤2,000 ms，从首字节起单交换 ≤10,000 ms（含 handler）。读头 3,000、读体 5,000、回复写 5,000 ms。单次 bind/listen 预算 1,000 ms，有序 drain 2,000 ms。 |
| 进度与总截止 | 每个阶段的实际期限取根、操作、阶段、交换、连接寿命及 B7 剩余预算的适用最小值。等待读写连续无进度 ≤1,000 ms。server 头/正文阶段每完整 1,000 ms 窗分别需 ≥256 原始头字节 / ≥1,024 正文字节，已完整的消息/阶段豁免当前未结束的窗。收字节不延长阶段绝对期限。 |
| 性能验收 | 三平台 VM/原生 O0/O3，32→64 KiB 明文，TLS 合法片段 4→8→16 KiB，五独立进程每档。每调用时间中位数相邻倍增比 VM ≤3、原生 ≤3.5，单调用新增 RSS ≤64 MiB。正常单次宿主工作段 ≤250 ms，外部 DNS/传输与熵单列。已进入可中断等待的取消至清退中位数 ≤100 ms、最大 1 s。压满配额、复用及关闭后检查资源归零。 |

**错误优先级。** 静态类型 `X04-TYPE-002`；入口先验 ABI 槽/外层动态类型 `X06-RUNTIME-002` 和线程/所属实例边界（异线程 `X06-RUNTIME-010`，异请求或过期实例 `X06-RUNTIME-025`），再按表验能力。B3 根安全点先取消 `X09-DRIVER-001` 后根截止 `X09-DRIVER-002`，子任务取消沿 `X06-RUNTIME-027`。再验句柄存活、标量语义和已到协议/本地阶段期限，按参数顺序验长度、行及元素，接着地址、额度、分配和宿主操作。等待唤醒及提交前重查根控制，其次本地截止，再交付阶段错误或成功。同一解析边界的报错优先原始语法/歧义、再已能判定的语义不支持、再合规消息超额。提前遇到读入上限立即终止，未读字节不参与比较。固定分配失败为 `X06-RUNTIME-011`。静态错退出 1、顶层根中断 2、未捕获 Runtime 错误 3。 [B3 取消和等待](20o-b3-1-time-implementation-plan.md) · [B7 共用错误](20o-b7-0-freeze.md#二共用-api-和错误)

| 候选稳定身份 | 类 | 触发 |
| --- | --- | --- |
| `HTTP_INVALID_INPUT` | Error | 本地值类型正确，方法、地址或 URL、状态、超时参数、头行/值或字节语义不合法。尺寸和配额另走 HTTP_LIMIT_EXCEEDED |
| `HTTP_STATE` | Error | 活句柄状态冲突（已有请求、draining、重复开始收发） |
| `HTTP_PROTOCOL` / `HTTP_UNSUPPORTED` | Error | 入站语法、完整性/唯一性失败，或可识别的协议/方法/特性超出子集 |
| `HTTP_TARGET_DENIED` | Error | 地址类别、解析后一致性或 peer 校验拒绝 |
| `HTTP_ADDRESS_IN_USE` | ResourceError | 重复绑定对应宿主地址占用 |
| `HTTP_DNS_FAILED` / `HTTP_CONNECT_FAILED` | ResourceError | 无解析结果或解析失败，或 TCP 尝试用尽 |
| `HTTP_IO_FAILED` | ResourceError | 普通 bind/listen/accept/poll/read/write 失败 |
| `HTTP_TLS_FAILED` | Error | B7 证书、名称、协议、取熵、截断或其他 TLS 失败，内部错误映射脱敏 |
| `HTTP_TIMEOUT` | ResourceError | HTTP 阶段、交换或全程期限触发；根控制单列 |
| `HTTP_LIMIT_EXCEEDED` / `HTTP_RATE_LIMITED` | ResourceError | 字节/内存/连接/队列/句柄额度，或固定窗计数和键槽额度。B7 保护额度拒绝映射到前者 |
| `HTTP_UNSUPPORTED_PLATFORM` | ResourceError | 构建目标缺必需宿主接线，入口预检拒绝 |
| `HTTP_INTERNAL` | Error | 依赖契约或封装内部异常，终止并清退 |

日志、诊断和 Debug 只允许固定操作、阶段、错误码、方向、封闭原因枚举、计数和耗时。无原始 URL、地址、路径、userinfo/query token、Authorization、Cookie/Set-Cookie、任意头值、正文、证书链、TLS alert、OS 或依赖格式化错误。敏感材料在测试传输记录外也须避免落盘。B7 SEC-001 的原范围和 2026-12-31（北京时间）/下一依赖刷新批取早规则继续生效。B8 若使用 logger 或调整整核合并特性须重开验证。 [B7 SEC-001](20o-b7-closeout.md#sec-001-整改)

## 七、依赖和载体身份

D-15 要求按目标静态内置固定 crate 及 feature 闭包。候选库的网络、TLS 和协议扩展开关以锁以及目标图为准。产品用显式模块/功能清单控制启用，检查 workspace 与 benchmark 两份新锁、许可原文、索引和源码摘要、撤回/公告、功能合并、实际 Runtime 与受控原生二进制。构建与复跑使用 `--locked`，通过供应链和独立审阅后方可纳入产品。系统链接依赖按目标证据登记，Runtime 无任意库加载或供应商类型暴露。候选首选 Hyper，前置解析阻断见 §八。Actix HTTP 作对照，`xiao-package` 持有的 ureq 只作参考。 [20P D-15](20p-day1-library-architecture.md#46-原生扩展与交付d-15) · [候选](assets/20o-b8/entry-20261207-b8-0/candidates.json) · [公告](assets/20o-b8/entry-20261207-b8-0/advisories.json)

| 项目 | 入口 → 候选 |
| --- | --- |
| 编号、类型 | 保留 1～159 已有分配及 100 墓碑，0 无效。候选 160～178 对应 §五顺序。C ABI 数值标签 27～30、类型标签 28～31 依次为 HttpClient/HttpResponse/HttpServer/HttpRequest，18 个带参数入口加 1 个空参入口采用固定 C 符号 `xiao_runtime_http_<name>`。 |
| Runtime / 生成器 | ABI 1.24 → 1.25，生成器 32 → 33，保留 16 字节 ABI 槽及 C 调用约定，借读参数、独立输出槽、状态码、请求上下文末尾掩码。纯入口沿既有上下文预检。VM、LLVM 都通过同一 Runtime 内核。 |
| 标准库接口 / TAC | 接口 1、TAC ABI 1 的兼容扩展候选。更新类型、IR/TAC、VM、LLVM 静态/动态 lowering、生成声明和 COFF 精确保留。句柄只能是运行期本地值，便携常量/容器零新编码。 |
| `.xiaoc` / `.xar` | 容器 1.0、归档索引 1.1 暂用原版本。生成器、ABI 区间、优化、intrinsic 摘要、stdlib tree、目标和静态特性刷新，归档记录实际标准库模块与能力。新必选编码如有需要先另裁定。 |
| 混代与回放 | 在运行或模块初始化前拒绝生成器、ABI、intrinsic 指纹、stdlib 身份不兼容的旧/新混用便携件及原生元数据。`.xiaoc` 报 `X11-XIAOC-001`，`.xar` 和原生元数据报 `X17-XAR-007`，退出 2、零用户事件。源码可用时走已有 stale-cache 重建，删源回放只接受同代兼容产物。原生加载前核真实链接身份，Windows 公共产品 COFF 须为 Complete。 |

## 八、独立审阅和签收

| 审阅项 | 必须具备的产品证据 |
| --- | --- |
| HTTP framing / 依赖适配 | 解析器在规范化前拒绝 CL/TE、重复头及非法空白，严格 chunk/trailer 和结束边界。证明同一输入只作一次权威 framing 判定，应用回调/交付与错误关闭都有计数。选型前先以成熟库的受审严格接口满足这组要求。 |
| TLS 信任与接线 | 固定 B7 provider/根/feature、验证和 SNI、ALPN，失败关闭。固定测试证书正例及过期、名称错、未知根、协商错、截断负例，覆盖整核 feature 合并和禁日志采样。 |
| 限流与资源 | 上限、上限加一、边界计费、慢速头/体、池压满、排队、丝毫未发布、短读写与有界内存。比较实现实际缓存与 B3/B7 上限。 |
| 目的地址、DNS 与重定向 | 本地隔离名称解析变化、IPv4/IPv6 归一化、混合禁用结果、peer 不一致、池 checkout 复查、3xx/凭据、无代理/解压出站副作用。实际 DNS 取消可观测。 |
| 取消、关闭、错误与能力 | B3 根取消/期限竞争、在 DNS/TCP/读写/分配窗口中断、drain 竞争、资源归零，旧槽保持。四种句柄归属和代际。缺位逐操作验证零宿主副作用，源/VM/ABI/原生 O0/O3、删源 `.xiaoc`、真实 `.xar` 同合同。 |
| 供给与发布 | 同一提交/tree、锁/特性、源码包/许可证/公告、Runtime、工件、平台工具、CI run/job/attempt、教程和复跑日志。产品候选冻结与发布前各扫描一次。 |

Hyper 1.13.0 可用作低层输运适配首选，但发布版 server 会折叠相同 CL、忽略与 TE 同现的 CL，client 会在上层观察前删 CL，且 chunk 扩展/Trailer 路径无法仅靠上层头表还原。Actix HTTP 3.22.3 的请求侧拒绝重复 Host/CL 及 TE+CL，源码仍允许块扩展/Trailer，且 codec 初始化要求会起定时任务的运行时。当前二者均未证明严格验收。先验证现有或上游成熟实现的严格接口、保留材料、任务与资源适配，再由中枢定下产品依赖。冻结坚持单一解析权威，禁止再写一个 HTTP parser 与库并跑。 [候选源码与探测](assets/20o-b8/entry-20261207-b8-0/README.md#候选与差异)

中枢登记一位未参与实现的 HTTP/网络安全主审及一位具名发布责任人。审阅发现写明可达条件、影响、严重度、修复及证据。严重为越权宿主访问、认证绕过、跨信任边界的消息错绑。高危为可达协议走私、敏感数据泄露、无界资源或取消失效。中危为受限的可用性或策略差异，低危为有限诊断或覆盖差异。严重/高危和任何必测缺证均阻断发布。剩余中低风险须主审和发布责任人书面记录范围、缓解、所有者、期限和触发器，身份变化触发差异复审。B8-0 选型签收、产品开工授权、产品审阅和发布签收各有独立证据。

## 九、教程与延期

同一篇 planned 教程草案包含 client（回环 HTTP 与隔离 HTTPS）和 server 两章。固定源码、UTF-8/LF stdout、空 stderr 及退出 0 在资产内。后续将 fixture 固定到 `tests/fixtures/docs/http/`，两种导入分别在三平台 VM 与受控原生 O0/O3 精确命中一条用例，逐字、退出和最小授权比对。HTTPS 对端使用固定测试证书、隔离解析、受控时间及测试专用信任材料，沿 B7 验证路径。公网和共享服务均在夹具范围之外。正式登记与产品教程按 D-21 门槛处理。 [教程草案](assets/20o-b8/entry-20261207-b8-0/tutorials/docs/UseDocs/library/http.md) · [20P D-20/D-21](20p-day1-library-architecture.md#32-示例即测试d-20状态门槛为-d-21)

延期项包括 HTTP/2/3、HTTP/1.0、WebSocket、代理与 CONNECT/Upgrade、Cookie jar/缓存、自动解压、自动跳转/重放、流式 API、Trailer/块扩展、Expect/1xx、关闭定界、服务端 keep-alive/pipelining、多路复用、IDNA/带 zone 地址、mTLS/自定义信任/实时撤销、服务端 TLS、数据库（B9）。
