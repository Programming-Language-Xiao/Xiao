# windows-minimal semantic matrix

原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。

core SHA256: `482b1d02d7d9253ed0eb6f66fa673224a10d03af29c1e4351ba44696482e32a6`

manifest SHA256: `44eacb3eb233a91f1d8b46a8c4ea956f274e8d30f766ab3cab49f4897e9eedfd`

Runtime SHA256: `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`

执行进度：12/12；重复缓存检查 3。状态：`{"success": 7, "rejected": 5}`。

| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |
|---|---|---|---|---|---|---|---|---|
| sub-iterator | 0 | plain | [success](sub-iterator-O0-plain/record.json) | None/None | N/A |  | 7.969 | not observed |
| sub-iterator | 0 | sub | [success](sub-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 29.015 | 1.262 |
| sub-iterator | 0 | sub repeat | [success](sub-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 26.734 | 1.262 |
| sub-iterator | 0 | sub-bcf-fla | [rejected](sub-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.937 | 93.371 |
| arithmetic-iterator | 0 | plain | [success](arithmetic-iterator-O0-plain/record.json) | None/None | N/A |  | 8.047 | not observed |
| arithmetic-iterator | 0 | sub | [success](arithmetic-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 28.656 | 1.311 |
| arithmetic-iterator | 0 | sub repeat | [success](arithmetic-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 26.64 | 1.311 |
| arithmetic-iterator | 0 | sub-bcf-fla | [rejected](arithmetic-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.016 | 78.14 |
| condition | 0 | plain | [success](condition-O0-plain/record.json) | None/None | N/A |  | 7.984 | not observed |
| condition | 0 | sub | [success](condition-O0-sub/record.json) | None/None | False | {'sub': 1} | 28.907 | 1.221 |
| condition | 0 | sub repeat | [success](condition-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 26.609 | 1.221 |
| condition | 0 | sub-bcf-fla | [rejected](condition-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.016 | 59.248 |
| static-loop | 0 | plain | [success](static-loop-O0-plain/record.json) | None/None | N/A |  | 7.922 | not observed |
| static-loop | 0 | sub | [rejected](static-loop-O0-sub/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 18.813 | 2.464 |
| static-loop | 0 | sub-bcf-fla | [rejected](static-loop-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 18.906 | 113.122 |

每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。

内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。

plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。
