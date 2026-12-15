# 23C-2B-2 先行调查

源码/语料只读复用B8/B7：B8 tutorials/fixtures.json及client-tls/server语料，tools/gates/b8-runtime-archives.py、b8-native.py，B7 frozen root.der/server.der/server-key.pk8、http/fixture.rs、client/tests.rs及server/tests.rs、UseDocs http/tls/concurrency。用户给出的B7 probes/tls.py路径在当前树不存在；实际门禁为tools/gates/b7-evidence.py/b7-tutorials.py及Rust TLS测试。原始历史JSON未改。

## 最小可行夹具

HTTPS成功需要固定私有CA/名称/墙钟。生产构建没有任意根导入，不能用公网、安装系统根或disable verification代替。B8已有`xiao-runtime-http/b8-evidence`特性启用`xiao-runtime/tls-test-support`，仅夹具ABI wrapper在XIAO_B8_TEST_LOOPBACK_TLS=1时安装B7根、固定校验时间和server.xiao.test→127.0.0.1映射；端口通过URL传，未查询公网DNS。XIAO_B8_TEST_LISTEN_PORT_FILE为同一夹具提供监听ready确认。

这些特性只在独立target/归档输出构建，不修改源，不覆盖产品Runtime/HTTP/固定工具清单。沿b8-runtime-archives.py同一次release编译并拆分HTTP专属成员，核对19个HTTP ABI归属、共享成员和allocator去重；产物archive receipt提供core/runtime-http/build SHA。不需要重编xiao-core来提供原生TLS根：生成的EXE显式链接夹具Runtime/HTTP，已有128×核心只负责CLI/codegen，环境hook在夹具HTTP ABI wrapper生效。核心版本和固定manifest/tool/plugin保持不变。不能将夹具证据写成生产根策略已扩展；不发布这些归档。

Windows构建命令见build-fixture-windows.cmd（-j2环境、VS+Ninja、独立D:/tmp/b84d/target-fixture和D:/Temp/23c2b-fixture-windows输出）；WSL等价`python3 tools/gates/b8-runtime-archives.py --fixture --target x86_64-unknown-linux-gnu --target-dir <isolated-fixture-target> --output-dir <new-output>`，XIAO_LLVM_AR/NM绑定固定SDK，CARGO_BUILD_JOBS=2。生成核心归档在输出根、HTTP在http/子目录；实际CLI通过XIAO_CORE_PATH/XIAO_RUNTIME_LIBRARY/XIAO_CLANG/XIAO_OPT等注入，HTTP按Runtime相邻目录发现并纳入身份。

## 可构造的实际CLI场景

1. HTTP 200/body长度、本地接受但不响应→HTTP_TIMEOUT、对端无响应关闭→HTTP_PROTOCOL（若真实返回不同保留失败）。
2. TLS1.3+ALPN http/1.1固定CA/SAN匹配成功；固定CA+数字IP不匹配SAN；相同server.xiao.test SAN但另一自签证书不受信，均不得返回HTTP响应。Python/OpenSSL只作为回环对端；B7私钥仅测试资产，临时PEM不上传。
3. HTTP在peer收到完整请求后通过已有原生启动nonce握手+cancel文件取消（非杀进程）：X09-DRIVER-001/exit2，验证peer EOF、finally及进程收割。握手复用native_control.rs/abi_env.rs正式入口，不改产品或用协议构建替代CLI。
4. client_open/close幂等40轮超过16活句柄额度，有限循环完成只证明可观测复用/无额度耗尽，不等于直接读取内部所有计数为0。
5. HTTP server reply/discard、close幂等，peer响应/EOF、进程退出后port拒绝新连接；另让程序持有未回复request退出，检查入口cleanup/drain导致EOF和监听关闭。

## 不能从公开CLI直接断言的项

实际发现的HTTPS能力阻塞：公开cli/ts/src/commands/index.ts requestedCapabilities仅接受allowEnvironment；无该flag时发undefined沿DEFAULT_CAPABILITY_MASK=0x7f，有flag只OR环境位0x80，crypto位0x100仍缺。request_tls最小plain实际CLI报X06-RUNTIME-026/build“原生构建缺少能力crypto”，不是TLS握手失败。fixture根/归档构建并不能补能力。不得改产品或调用协议/NativeBuild替代实际CLI，因此HTTPS成功、SAN不匹配/不受信证书的混淆运行本批not_run。初次失败的argv/响应/保旧证据在windows/summary.json；之后--skip-https只隔离已知阻塞，不放宽运行断言。

Rust b8_1_http_client包括time_and_cancel、资源预约/pool/response额度回收；b8_2_http_server包括跨线程drain.start/finish、partial连接关闭及server_snapshot/limits::snapshot归零。内部测试能读取计数，Xiao公开API没有这些计数，也不允许把普通HTTP句柄跨线程传递。故混淆EXE无法直接读取全局内部“资源全部归零”，也不能把外部EOF/进程终止伪装成同等证明。普通Rust原始测试可作补充证据并单列，不替代混淆CLI。

本批可测运行级取消、请求超时、显式关闭/丢弃、入口退出cleanup及外部无残留监听/peer线程；精确并发close与request/close/drain竞争矩阵、内部pool/socket计数归零、TLS取消各状态/close_notify竞争属于未完整覆盖，须标not_run/partial。不能用process kill冒称取消语义，不能用本机复用40轮冒称所有资源上限压力测试。
