# windows-server HTTP/TLS/取消回执

实际CLI构建与可执行文件运行分开统计。record status=success表示对应语义断言通过，可能是预期HTTP_TIMEOUT/HTTP_PROTOCOL/取消退出，绝不表示错误请求成功。旧失败保留，不以complete升级为全范围关闭。

complete=True；构建=9，运行=9。

| build | status | exit/code | cache_hit | EXE SHA |
|---|---|---|---|---|
| server-plain | success | 0/None | N/A | 0885e307f6dc31670a237972176faa6465da8f5486f2bcc5403401fbbd4af5eb |
| server-fla | success | 0/None | False | 345221254f17f3dcba305543756d6e0cc0d6dd9f39f190e4f51a1e5e09201eae |
| server-repeat | success | 0/None | True | 345221254f17f3dcba305543756d6e0cc0d6dd9f39f190e4f51a1e5e09201eae |
| server-discard-plain | success | 0/None | N/A | b04ab149a9d42bd8f799ded176dd19724a42e347939a0f39936c878b2b6d1a14 |
| server-discard-fla | success | 0/None | False | 412ba672470c282f6104987ad7ec8e834fdf4a334c3cfab61a59f7a9ccfedc53 |
| server-discard-repeat | success | 0/None | True | 412ba672470c282f6104987ad7ec8e834fdf4a334c3cfab61a59f7a9ccfedc53 |
| server-exit-drain-plain | success | 0/None | N/A | 913b9853593dc2e54c65f4c9cb27154dfeaf3c81582b120b3c94147a163f7f50 |
| server-exit-drain-fla | success | 0/None | False | 94c8982089ed58ae94e898e6de487f73f0f13e86c1239e5e3008c3c558ab5d1c |
| server-exit-drain-repeat | success | 0/None | True | 94c8982089ed58ae94e898e6de487f73f0f13e86c1239e5e3008c3c558ab5d1c |

| run | scenario | status | runtime exit | stdout / stderr hex | peer EOF / listener closed |
|---|---|---|---|---|---|
| server-plain | server | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-fla | server | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-repeat | server | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-discard-plain | server-discard | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-discard-fla | server-discard | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-discard-repeat | server-discard | success | 0 | 300a300a310a310a4745540a2f68656c6c6f0a636c6f7365640a /  | True / True |
| server-exit-drain-plain | server-exit-drain | success | 0 | 300a300a310a310a2f68656c6c6f0a /  | True / True |
| server-exit-drain-fla | server-exit-drain | success | 0 | 300a300a310a310a2f68656c6c6f0a /  | True / True |
| server-exit-drain-repeat | server-exit-drain | success | 0 | 300a300a310a310a2f68656c6c6f0a /  | True / True |

原始summary.json含argv、CLI JSON、源码/核心/Runtime/HTTP/manifest证据SHA；*.stdout/stderr.log、*.run.*和identity原字节保留。运行端口和时序随次变化，但被测stdout/stderr逐字比较，不归一化。TLS请求若在plain构建因crypto能力拒绝，仅为build failed/not_run TLS，不是证书失败。

网络观测只证明本次peerEOF/监听关闭和线程结束；40轮client复用不是内部全计数归零。内部test报告独立，不能替代混淆CLI。
