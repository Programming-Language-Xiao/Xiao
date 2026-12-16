# 23C-2B-2 TLS/HTTP/取消/close/drain语义回执

本批仅探针、证据、设计，不改产品/Runtime/ABI/registry/限额/根README，不commit/push/发布，网络只用回环。不将Rust内部测试或历史VM/协议证据替代混淆实际CLI。

## 调查与精确阻塞

先行结论、源路径、构建配置与可见边界见 [investigation.md](investigation.md)。固定B8夹具release归档通过`xiao-runtime-http/b8-evidence`启用`xiao-runtime/tls-test-support`，仅显式夹具env安装私有CA/名称映射/校验时间。独立target和输出，不修改清单、插件/工具或生产Runtime，现有128×核心继续实际CLI构建并以XIAO_RUNTIME_LIBRARY选择fixture Runtime、相邻http归档纳入身份。Windows完整夹具构建约6分钟，原命令和Cargo日志保存；是否真能HTTPS通过必须由实际CLI决定，不能因为fixture存在而推断。

**本批HTTPS运行not_run：公开CLI没有crypto能力授权选项。** 默认0x7f缺crypto0x100，--allow-environment仅加环境位。Windows request_tls plain实际构建报X06-RUNTIME-026/build，旧EXE保持、无新IR/成功缓存。最初[summary](windows/summary.json)和https-plain.stdout.log保存真实失败。不能把缺能力误称证书错误，也不能用直接协议/驱动Rust API替代实际CLI来冒称混淆HTTPS已测。TLS1.3本地对端、固定CA/名称失败脚本已写，但被此产品能力边界阻止；若未来产品显式能力入口获批，才能开启这些场景。

## 实际CLI HTTP可测子集

[probe.py](probe.py)每源plain、O0 FLA首次miss、repeat hit并核对EXE SHA。运行case复用相同源码和动态回环端口：HTTP200/body、请求timeout、peer无响应关闭、请求挂起后正式原生运行控制nonce/cancel文件、40轮client open/close/重复close、server reply/discard/重复close、持有未回复request退出cleanup/drain。所有case包含实质分支/循环，让FLA报告正计数；内嵌新128×预算及http组件/归档SHA须匹配。

构建与执行原始记录见windows-http/summary.json、linux-http完成后对应目录。expected failure（HTTP_TIMEOUT、HTTP_PROTOCOL、X09-DRIVER-001）是构建成功后预期错误语义，不计作构建rejected；每个record同时保留runtime exit、stdout/stderr原字节和peer观测。对照plain/FLA/repeat必须逐字一致，不用换行归一化。真实退出/错误码不符合预期即failed，不改断言。取消在peer收到完整请求后写入绑定私有nonce的取消文件，不用kill；peer EOF与子进程收割分别记录。

server用B8 fixture ready端口文件确保已监听，再由外部Python客户端连接；回应必须200+ok或discard/exit-drain无响应EOF，退出后新连接应拒绝。只有本次监听关闭事实，不把time-wait TCP状态称泄漏。40轮句柄复用超过16客户端额度，证明有限循环无额度耗尽，不证明进程内所有pool/socket/DNS/response计数恒为0。

## 内部取消/drain/资源归零补充

独立执行已有Rust精确测试http::client::tests::b8_1_http_client、http::server::tests::b8_2_http_server，-j2/单测试线程，保留原始日志及精确1passed计数。client测试含根/子取消、deadline、timeout、连接池回收、TLS负例与资源计数；server含跨线程drain.start/finish、已交付/partial请求关闭和limits快照归零。这是**未混淆内部测试补充**，不能写成混淆产物内部计数已归零。

混淆可观察层为有限句柄复用、EOF、监听关闭、取消交付、finally/退出后无存活子进程/peer线程；内部资源全计数、并发client_close/request竞态、server跨线程精确drain/close竞态、TLS取消状态/close_notify竞态的混淆差分本批not_run/partial。普通句柄不能跨线程且内部计数未公开，不能通过探针猜测或读取产品私有内存冒充支持。

## macOS后续设计（不改workflow、不dispatch）

已存在macOS HTTP离线超时/128×语义证据，但本批新增场景未真机。将同probe.py脚本用于Apple runner需先解决公开CLI crypto授权阻塞（独立产品审批范围，非本批擅改）；HTTP场景可复用b8-runtime-archives.py --fixture目标aarch64-apple-darwin与现有SDK、MACOS manifest（libresolv.tbd内容绑定）。固定TLS CA只在独立feature产物、XIAO_B8_TEST_LOOPBACK_TLS显式启用，不污染生产。新增独立步骤放现有HTTP后，完整原始日志与policy身份校验，-j2串行；fixture/server/client超时均有界，always上传partial。不要自动用公网、系统根安装或关闭SAN/证书校验绕过。

待证据：macOS本批HTTP/取消/close/drain外部行为；HTTPS实际CLI授权后成功与证书/SAN失败；完整TLS取消/EOF/close_notify/资源计数归零混淆差分；各平台生命周期/宿主副作用负例和独立复审。无发布授权。

## 最终结果（本地）

[audit.json](audit.json)核验通过。Windows有效子集由windows-http（6构建/15运行）+windows-server（9构建/9运行）组成，WSL linux-http为15构建/24运行；每平台共15次选定实际CLI构建（5源×plain/FLA/FLA-repeat），24次实际运行。所有FLA首次miss、repeat hit、EXE SHA相等，运行与plain逐字差分零；每平台9次是预期错误运行（timeout/peer-close/cancel各3次），其余15次运行exit0。expected-error的测试status=success仅指错误码/退出/字节断言通过，不是请求成功。

HTTP成功回环收到200和2字节body；HTTP_TIMEOUT/HTTP_PROTOCOL为recoverable exit3；真正nonce绑定取消为X09-DRIVER-001/exit2，peer观测EOF，未杀被测进程。client close幂等40轮输出40；server回应200或discard/未回复请求退出时EOF，退出后监听新连接拒绝。每次proc被wait收割、peer线程完成；没有把这些外部事实当作内部全局计数证明。

两平台HTTPS plain构建各有真实X06-RUNTIME-026/build（缺crypto），三项TLS运行状态均not_run：TLS1.3成功、可信链名称不匹配、不受信证书。证据分别windows/和linux-tls-blocker/，complete=false保留；没有发生实际HTTPS握手，不能写成证书校验差分通过。初版untrusted证书模板还使用当前时间生成，与B8固定校验墙钟不同，即便未来能力入口可用也须先冻结覆盖该墙钟的证书有效期，才能隔离“不受信链”与有效期原因；本批未将此模板当证据。

内部补充每平台2个精确Rust测试均1passed/0failed/0ignored，包括B8 TLS peer/取消/deadline/drain/计数回收，但没有混淆，单列为supplemental，不填补公开CLI TLS阻塞或混淆内部资源计数缺口。Windows/WSL socket-buffer峰值在测试日志约128/256KiB，非本批混淆运行RSS测量。

夹具归档素材与Cargo原始日志保存在windows-fixture/、linux-fixture/（只上传摘要/构建日志，不上传私有key或整归档）。Windows Runtime/HTTP SHA为4c9e131d.../92e772f1...；完整SHA、编译features、19个HTTP ABI归属与成员计数以archives.json为准。原128×核心和工具manifest未改，所有新身份绑定夹具Runtime/HTTP真实SHA；这不是生产归档认证或发布。初版Host:local失败保留在windows-http最后一行，正式server目录改用127.0.0.1，未覆盖该失败。

本批完成：有限HTTP实际CLI/FLA/cache差分、运行级取消、close/exit-cleanup外部行为，及普通内部计数补充。未完成：实际CLI HTTPS/证书/SAN差分、TLS取消/close_notify竞争、精确并发close/drain矩阵、混淆内部计数归零、macOS本批真机、完整生命周期/宿主副作用负例。macOS只给设计，不改workflow、不dispatch；独立复审与发布未授权。

Python编译、逐项字节/身份/缓存/精确测试审计和文档检查均通过；清理清单windows-cleanup.json/linux-cleanup.json保存约370MB逐文件摘要，linux-generated-target-cleanup.json另记录删除本批新建target的468.1MiB。没有清理此前已存在的Windows共享target；保留独立fixture归档与原始Cargo回执便于复核。


## 23C-TLS-CAP 增量

新增显式 CLI crypto 能力入口后，Windows/WSL 离线 TLS 1.3 成功、信任失败与受控取消对照已完成；
旧的“无入口”调查和 not_run 原始记录保持历史原字节。
最新范围、材料、初跑失败与剩余项见 [crypto-cli 回执](crypto-cli/README.md)。
