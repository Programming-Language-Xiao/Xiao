# Windows HTTP 1B：failed

原始 [summary.json](summary.json) 保留：plain 成功，stdout `0\n0\n1\n1\n`，运行 exit=3 / HTTP_TIMEOUT；base 混淆 exit=2、X11-PROTOCOL-007/build。旧 EXE 保持、无新 IR、无成功缓存均为 true。没有有效 HTTP miss/hit/恢复或内嵌 HTTP 摘要成功证据。

`--http` 是探针的输入参数，不是 Xiao CLI 选项。探针将归档复制到 runtime 相邻的 `http/xiao_runtime_http.lib`，产品按该路径发现。实际捕获的固定 linker argv 明确包含该归档，路径/参数并未漏传。文件存在，SHA 与本地当前 `core/rust/target/release/xiao_runtime_http.lib` 相同；构建来源日志为 [windows-http-ninja-build.log](../windows-http-ninja-build.log)，其中同次构建了 xiao-runtime 和 xiao-runtime-http。plain 成功也证明该组合可以链接运行；这不是所有 ABI 配置兼容的证明。

[diagnosis.json](diagnosis.json) 记录实际 CLI、实际进程命令、材料 SHA 与保护断言；CLI 原始返回见 [diagnose.stdout.log](diagnose.stdout.log)。协议清除了 backend 错误详情，stderr 为空，故另保留实际 linker 所用目标文件并重放，只替换临时 object、输出及 map 路径。此重放是诊断，不是产品 CLI 成功证据。

[link-replay.json](link-replay.json)、[fixed-link.stderr.log](fixed-link.stderr.log) 显示：c-ares 对 `if_indextoname`、`GetAdaptersAddresses`、`GetUnicastIpAddressTable` 等 iphlpapi 函数引用未解析，同时 `__imp_strcmpi` / `__imp_strnicmp` 未解析。仅在独立重放加入 iphlpapi.lib 后，[fixed-link-iphlpapi.stderr.log](fixed-link-iphlpapi.stderr.log) 剩余 strcmpi/strnicmp 两项，仍失败。

根因落在当前固定混淆链接配置：/NODEFAULTLIB 下的显式系统库/CRT 选择不足以满足本次 HTTP c-ares 归档。产品 toolchain.rs 的 plain HTTP 路径额外指定 iphlpapi 并调整 CRT 默认库；混淆路径跳过这些 plain 参数，使用 windows.json 固定 link_inputs（没有 iphlpapi）。实际混淆 argv 包含 msvcrt.lib、ucrt.lib 及 /NODEFAULTLIB。没有把仍未解析的 CRT 导入归因到缺失归档，也未宣称已经完全证明具体 CRT 修复方案。

按任务约束停止此子项为 failed，不改产品/Runtime/清单，也不靠改探针伪造成功。初版诊断的 replay*.log 因未处理 `-out:` 输出参数而失败，记录在 diagnosis.json 的 replays；它们不是根因证据。后续 replay-http-link.py 修正重放路径并输出以上 fixed-link 日志。

SHA256：

- core_sha256: `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`
- manifest_sha256: `4bb620f6cdb40ef59dd1f91f6be9f642bacf08886ec79cab51995671c5a33078`
- http_sha256: `9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1`
- release_http_sha256: `9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1`

原始 plain EXE SHA：`b35c518cba62dea76e1380738dc71a003d4a0d6fc760cf01d971627e786c7ec0`。HTTP base/variant runtime SHA、运行 stderr hex 详见原始 summary.json。complete=false；R4 未关闭。
