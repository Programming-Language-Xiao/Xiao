# linux-tls-blocker HTTP/TLS/取消回执

实际CLI构建与可执行文件运行分开统计。record status=success表示对应语义断言通过，可能是预期HTTP_TIMEOUT/HTTP_PROTOCOL/取消退出，绝不表示错误请求成功。旧失败保留，不以complete升级为全范围关闭。

complete=False；构建=1，运行=0。

| build | status | exit/code | cache_hit | EXE SHA |
|---|---|---|---|---|
| https-plain | failed | 2/X06-RUNTIME-026 | N/A | not_generated |

| run | scenario | status | runtime exit | stdout / stderr hex | peer EOF / listener closed |
|---|---|---|---|---|---|

原始summary.json含argv、CLI JSON、源码/核心/Runtime/HTTP/manifest证据SHA；*.stdout/stderr.log、*.run.*和identity原字节保留。运行端口和时序随次变化，但被测stdout/stderr逐字比较，不归一化。TLS请求若在plain构建因crypto能力拒绝，仅为build failed/not_run TLS，不是证书失败。

网络观测只证明本次peerEOF/监听关闭和线程结束；40轮client复用不是内部全计数归零。内部test报告独立，不能替代混淆CLI。
