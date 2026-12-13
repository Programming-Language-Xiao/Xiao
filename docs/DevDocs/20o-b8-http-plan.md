# 20O-B8. HTTP 客户端/服务端实施规划

> **B8-4D 状态（2026-12-13）：内部收口（可合并/交接），未授权产品发布。** fast `49002545567`（head `2875af26`）最终六绿、macOS attempt 2 复核成功；full `48980601612`（head `b2ac7cd1`）Linux job `150731830395` 重跑后最终 success。B3-7F/macOS 波动继续观察，持续 DoS/服务端 TLS/公网与公共 CA 边界保留。冻结出口不变。[最终汇总](assets/20o-b8/entry-20261213-b8-final/README.md) · [最终记录](assets/20o-b8/entry-20261213-b8-final/signoff.json) · [B9 交接](assets/20o-b8/entry-20261213-b8-final/b9-handoff.md)

> **B8-4 收口计划（2026-12-09）：** [安全、互操作与收口](20o-b8-4-closeout-plan.md)

> **B8-0 契约已由中枢有条件签收（2026-12-07）：协议/API/限制/能力/教程冻结通过，依赖与严格帧接口仍阻断，B8-1 不得开工。** [B8-0 冻结](20o-b8-0-freeze.md) · [签收](assets/20o-b8/entry-20261207-b8-0/signoff.json)

> **B8-3A 语言/ABI/VM 接线已签收（2026-12-08）：** [签收](assets/20o-b8/entry-20261208-b8-3a/signoff.json)
>
> **B8-2 服务端内核已签收（2026-12-08，附待补项）：** [签收](assets/20o-b8/entry-20261207-b8-2/signoff.json)
>
> **B8-1 客户端内核已签收（2026-12-07，附待补项）：** [签收](assets/20o-b8/entry-20261207-b8-1/signoff.json)
>
> **B8-0B 已签收（2026-12-07）：帧判定/发送预检/三平台可取消 DNS/macOS 原生闭合，批准 httparse 1.10.1 + c-ares 13.1.0 静态组合，B8-1 可开工。** [签收](assets/20o-b8/entry-20261207-b8-0b/signoff.json)

> **B8-0A 候选建议。** `httparse 1.10.1` 的版本、特性及双锁增量可提交中枢签收。同步 IO 沿 Runtime，HTTPS 沿 B7。严格帧、三平台 DNS 和原生 Darwin 仍是 B8-1 前置。 [候选回执](assets/20o-b8/entry-20261207-b8-0a/README.md) · [签收建议](assets/20o-b8/entry-20261207-b8-0a/signoff-recommendation.json)
> B8 覆盖 HTTP 客户端/服务端、超时、限制、取消、连接/关闭 drain；不实现数据库（B9）。
> TLS 只使用 B7 冻结的引擎/策略，不自研 TLS/HTTP 协议栈；默认校验、失败关闭。
> B8 不回写 B2-C/B3/B7 历史快照；不跑旧721；registry/教程仅在功能、平台与安全审阅范围通过后升级。

## 一、入口与范围

| 项 | 当前状态 |
| --- | --- |
| B3 | 简单宿主库尚未完成；产品依赖其 time/取消契约，绑定B3实际收口身份 |
| B7 | 安全批尚未完成；产品依赖其TLS引擎/信任策略/随机/密钥边界及独立审阅，绑定B7实际收口身份 |
| B2-C | 最终公共收口尚未完成；产品以最终源码/ABI/Runtime/生成器和归档身份为基线 |
| B0 | D-12 网络方向已确认：成熟依赖、TLS默认校验、强制限额/超时、未经安全审阅不发布 |
| 网络能力现状 | 20D冻结network为bit 3且掩码允许；当前Runtime无Network能力消费者/网络ABI，B8须真实接通并验证缺位负例，不能把位存在当成已实施隔离 |
| 本批目标 | HTTP client/server、超时/限制/取消/关闭drain |
| 未做 | HTTP/2/3、代理、Cookie jar、HTTP缓存、WebSocket、数据库(B9) |
| 状态 | http初始未登记；验证/审阅后按范围升级 |

B8 是 **网络协议批**，不是替代B7安全批的安全审阅，也不是数据库批。HTTP头部/正文/分块/keep-alive/连接池/关闭drain必须有界；网络能力缺失时必须在DNS、bind或connect之前拒绝，不能只在文档或归档中声明能力。

### 1.1 要做

1. 探测成熟HTTP候选实现/依赖/版本/特性/许可证/维护/安全公告及三平台构建；
2. 冻结HTTP版本与RFC子集、URL/请求目标、方法/状态/头/正文/分块/重复头/keep-alive行为；
3. 冻结client请求/响应字节表示、超时预算/取消/连接池/关闭drain、重定向/重试/凭据范围；
4. 冻结server绑定默认值/路由与路径规范化/处理器并发/请求解析/响应/关闭drain；
5. 冻结TLS与B7引擎/信任策略接线，默认证书/主机名校验及不降级规则；
6. 冻结头部/正文/连接/请求速率/总超时/重定向/并发/队列/keep-alive上限和错误优先级；
7. 实现client/server、教程/示例/错误/资源/安全测试；
8. 接通类型/IR/TAC/VM/LLVM/归档、std/stdlib双路径、能力/隔离；
9. 安全/网络审阅、三平台/CI、registry按验证范围升级。

### 1.2 明确不做

- 不实现HTTP/2、HTTP/3、WebSocket、代理、缓存；
- 不实现数据库/驱动（B9）；
- 不自研TLS/HTTP协议栈；不提供跳过校验/降级/无限重定向、隐式代理/重试或Cookie全局状态；
- 不改变B3/B7语义、B2-B6数值/值模型/工具边界；
- 不新增未冻结能力位/错误码/intrinsic/ABI；
- 不提前升级registry/教程，不跑旧721。

## 二、开工闸门

1. B2-C最终公共收口、B3完成、B7安全审阅与收口均通过后才可产品实施；此前仅能经明确授权做B8-0探测/冻结；
2. B7 TLS引擎/信任根/证书校验/能力及产物身份冻结；
3. B3 time/取消/宿主能力/教程模板稳定；
4. 候选HTTP依赖版本/特性/锁/许可证/漏洞/审计状态及B3/B7/B2-C基线身份已记录；
5. 20D `network`位的声明、Runtime执行检查、归档需求和缺能力负例均可复现；
6. 三平台目标/工具链/CI可用；
7. 唯一任务根、独立target/Runtime/缓存已建立；
8. HTTP精确API/版本/限制/错误/教程未冻结项列入B8-0，不得先写产品后补冻结。

## 三、分批执行

### B8-0：探测、冻结与安全审阅计划

1. 冻结威胁模型：恶意服务端/客户端、攻击者控制URL/头/正文、超大输入、慢速发送、解析差异/请求走私、DNS变化、重定向循环、取消/关闭竞态；明确本库是否防护应用层SSRF及其边界；
2. 探测成熟HTTP实现及版本/特性/许可证/维护/安全公告/三平台构建；绑定依赖锁和真实源码/工具身份，不手写HTTP解析器；
3. 冻结HTTP版本/RFC子集（首批HTTP/1.1及对应HTTP语义/消息语法RFC版本）、方法白名单/状态/头/正文/分块/Trailer/Expect/100-continue；默认拒绝CONNECT/TRACE/Upgrade/隧道与pipelining，例外须另裁定；HTTP/2/3、WebSocket后置；
4. 冻结消息解析与请求走私防护：CRLF/obs-fold/非法字段名、重复Host、重复或冲突Content-Length、Transfer-Encoding与Content-Length并存、chunk边界/溢出/Trailer的处理必须唯一且有负例；禁止前置代理与后端解析歧义，无法接受时整次拒绝并关闭连接；
5. 冻结client：
   - URL scheme/authority/userinfo/端口/IDNA/百分号编码和请求方法/头/二进制正文/响应表示；冻结允许的http/https scheme及用户信息处理；
   - 明确loopback/private/link-local/multicast目的地址策略；若限制，须在DNS解析后和每次重定向后复核解析地址以防DNS rebinding；若不限制，清楚说明network能力授予的宽泛访问范围及调用方SSRF责任；
   - 每跳与总截止时间、DNS/连接/读写超时、取消清理、连接池/每主机与全局上限/关闭drain；
   - 自动重定向默认关闭；若开放，冻结状态码/次数/循环/跨origin认证头、Cookie与客户端证书隔离/HTTPS降级/方法与正文重放；禁止默认自动重试非幂等请求；
   - 无隐式代理、Cookie jar、环境代理读取、Content-Encoding自动解压；若有明确扩展，必须独立冻结资源与凭据规则；TLS只调用B7冻结策略且不得协商到B8未支持的协议；
   - 冻结完整物化或流式API；若完整物化，所有请求/响应体须在公布前满足绝对字节上限；若流式，另冻背压、取消、部分交付和释放协议；
   - 连接池身份至少区分scheme/host/port/TLS策略/客户端身份；
6. 若B7未交付B8所需TLS角色/传输适配，退回B7另批，不在B8私自实现第二套TLS；
7. 冻结server：
   - 默认绑定地址（建议loopback）、显式暴露到其他接口的方式/能力、端口0/重复bind与平台错误；
   - 路由/处理器签名和调用方式、原始request-target/百分号解码/点段、编码斜线/无效UTF-8处理；处理器并发/有界队列容量/每连接请求数；
   - 每请求/总截止时间、头/正文读取速率、慢速客户端处理、keep-alive空闲时限、TLS接线；
   - 关闭时停止接纳、取消未开始请求、已运行处理器如何drain及截止后关闭连接；响应头防CRLF注入、禁止冲突framing；不得创建无界隐藏线程/任务队列；
8. 冻结请求/响应头重复字段语义、Hop-by-hop字段处理、Content-Length/Transfer-Encoding唯一规则、压缩内容和Trailer行为；二进制正文所有权、输出上限及失败原子性；
9. 冻结全局/每连接/每主机的头部字节数、正文、并发连接、排队请求、速率窗口/单调计时来源及限流键、keep-alive、重定向和超时上限；冻结请求/响应日志对userinfo、query token、Authorization/Cookie、敏感头和正文的脱敏；给出错误身份/优先级及TLS错误脱敏；
10. 冻结能力边界：网络位必须在DNS、bind、connect和读写宿主流之前检查；缺位负例确认无DNS/套接字副作用；证据与`.xar`实际所需能力一致，不新增/复用未冻结位；
11. 冻结client/server精确签名、参数/返回/效果/所有权/资源/性能预算；明示各阶段截止时间共用总预算，不因重定向/重试重置；
12. 按20P D-15静态内置依赖，固定版本/特性/锁/许可证/安全公告/审计来源/`--locked`，禁止运行时任意动态加载；冻结新增Runtime值/intrinsic/ABI/生成器/标准库接口/`.xiaoc`/`.xar`身份和旧产物拒绝/缓存规则，不回写历史基线；新增intrinsic/值类型按20P升级ABI并更新指纹，保留既有编号和ID 100墓碑；
13. 建立安全/网络审阅清单：TLS信任、请求走私差异、头/正文/速率/连接上限、SSRF/重定向、DNS变化、取消/关闭、日志脱敏/能力；定严重度和未解决风险签收规则；
14. client/server各写完整教程章节（同一`docs/UseDocs/library/http.md`，按D-20配固定示例），进入VM/受控原生逐字输出与退出码CI；示例只依赖隔离的本地服务/测试证书，不依赖公共互联网或共享服务；registry保持planned；
15. 记录延期能力（HTTP/2/3、WebSocket、代理、Cookie/缓存、自动解压等）。

退出：协议子集、消息解析/走私拒绝规则、API/TLS/能力、限制/错误/依赖/版本、审阅计划和client/server两章教程冻结；未写产品，也不由B8-0本身授权产品并行实施。

### B8-1：HTTP 客户端

1. 按冻结的HTTP/1.1子集实现请求/响应、头、正文、分块与连接复用；
2. TLS默认校验、总截止时间/DNS/连接/读写超时、真实取消与连接池/关闭drain；
3. 默认不自动重定向/重试；启用行为严格遵守跨origin凭据剥离、HTTPS降级与重放规则；
4. 无network能力时在DNS前拒绝；限制URL/头/正文/连接/队列/重定向，拒绝 framing 歧义；
5. 局部HTTP服务互操作、DNS/取消/响应畸形/资源负例、安全测试和离线教程。

退出：client内部可用；TLS默认校验，网络能力有效，有界/可取消且无隐式降级。

### B8-2：HTTP 服务端

1. 默认loopback监听；非loopback绑定显式指定且网络能力不足时在bind前拒绝；路由/处理器/请求/响应/并发按冻结API；
2. 头/正文/连接/队列/速率/截止时间/慢速发送与空闲keep-alive上限；请求 framing 歧义立即拒绝并关闭连接；
3. 有界调度、取消/关闭drain、已运行handler清理及截止后套接字关闭行为；
4. TLS仅按B7冻结能力与策略接线，证书失败不得降级为明文；
5. 走私/慢速请求/资源/取消/关闭/并发压力和本地互操作测试；教程只访问隔离本地服务。

退出：server内部可用；无能力不bind、有界/可关闭，抗慢速连接和消息走私的冻结负例通过。

### B8-3：语言、双路径与承载

1. client/server类型/IR/TAC/VM/LLVM/归档；
2. std/stdlib双路径、导出/移除/隔离；
3. 消费20D既有network位；若B7-0修订增加了能力，按修订的掩码/产物版本统一接线；运行时与`.xar`检查都必须生效；
4. 取消/超时/关闭drain；
5. B1七库20/17/双精确/28守卫；
6. 三平台VM/原生O0/O3。

退出：两库内部全链路一致；无第二套HTTP/TLS语义。

### B8-4：安全、互操作与收口

1. HTTP framing/走私、TLS/重定向/凭据、头/正文、DNS/目的地址策略、慢速连接/取消/关闭测试；
2. 三平台互操作/CI/资源/性能；记录实际候选二进制与工具身份；
3. client/server两章完整教程进入VM/受控原生逐字输出与退出码CI；client章使用隔离本地server，TLS只用测试证书，不依赖公共互联网；registry只升必测与审阅通过范围；
4. 独立B8网络/HTTP安全审阅通过；不能用B7 TLS依赖已审阅来替代B8协议审阅；
5. B1七库20入口/17资源/双精确/28守卫回归通过；不跑721条F10；
6. 完整workspace测试/Clippy/fmt、benchmark/驱动自检、`check:lock`及docs/UseDocs/layout/覆盖率门禁；依赖许可证/漏洞扫描；
7. 保存产品源码/B2-C/B3/B7/Runtime/工具/依赖/平台、CI run/job/attempt和原始失败/重试日志；
8. 形成B9数据库交接。

退出：功能、独立网络安全审阅、资源/性能、三平台、教程和完整工程门禁全部通过，才记B8内部收口。失败/缺项/不可验证只能受限交接，不得升级registry/教程；B9未开始。

## 四、证据矩阵

| 层 | 必测 |
| --- | --- |
| client | URL/请求/响应/头/正文/分块/TLS/各阶段与总超时/取消/重定向/凭据/目的地址 |
| server | bind默认/路由规范化/并发与队列/头/正文/framing/速率/慢速连接/截止时间/关闭drain |
| HTTP framing | 重复Host/Content-Length/Transfer-Encoding冲突/chunk边界/Trailer/obs-fold/CRLF注入 |
| TLS | B7策略接线/信任根/默认校验/SNI/协议/套件/失败关闭/无网络能力越权 |
| 安全 | 请求走私/SSRF与DNS变化/重定向凭据/DoS/日志脱敏/能力负例 |
| 依赖 | 静态内置/版本/特性/锁/许可证/漏洞/审计 |
| 管线/平台 | 类型/IR/TAC/VM/LLVM/归档/双路径、三平台/CI |
| 边界 | 无HTTP/2/3/代理/缓存/B9、无自研协议/721 |

## 五、退出条件

1. B8-0 HTTP子集/framing拒绝/API/限制/错误/TLS/能力/依赖/审阅冻结；
2. client/server内部实现通过；
3. TLS默认校验、超时/取消/关闭drain、头/正文/连接上限通过；
4. 安全/网络审阅通过；
5. 双路径/隔离/三平台/CI；
6. 教程进入CI，registry只升验证范围；
7. B1七库20入口/17资源/双精确/28守卫功能回归通过，不运行或引用721条F10；
8. 无HTTP/2/3/代理/缓存/B9、无自研协议/不安全开关/未冻结ABI增量/721；
9. B9交接明确；B8内部收口。

## 六、风险与禁止

- 自研TLS/HTTP协议栈或复用过时依赖；
- 跳过证书校验/主机名/降级；
- 无头/正文/连接/重定向上限；
- 慢loris/请求走私/重定向循环；
- 关闭时不drain或泄漏连接；
- 日志泄露凭据/头/正文；
- 提前升级registry/教程或跑721。

## 七、交接

B8完成后进入B9数据库批：SQLite→PostgreSQL→Redis→MySQL，首批有界连接池；每驱动教程/示例/独立数据库能力/凭据/审计/池关闭/服务测试。

新 Agent 先读：

1. [B7安全批规划](20o-b7-security-plan.md)；
2. [B3宿主库规划](20o-b3-host-libraries-plan.md)；
3. [官方库总纲](20o-official-library-program.md)；
4. [20P Day-1架构](20p-day1-library-architecture.md)；
5. [B2-C最终收口](20o-b2-c-final-closeout-plan.md)。

## 八、落点

```text
stdlib/http.xiao
docs/UseDocs/library/http.md                           单模块教程（client/server两章）
docs/module-registry.json
core/rust/crates/xiao-*/                               类型/IR/VM/LLVM/网络依赖
docs/DevDocs/assets/20o-b8/entry-<date>/               B8证据
```

本页只规划B8；B9仍后置。
