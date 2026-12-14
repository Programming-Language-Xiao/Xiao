# linux-minimal semantic matrix

原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。

core SHA256: `92ef22ed3bd3abed36bce73c8fdcd850da8ed32e07c57db15a44ded901ee85ec`

manifest SHA256: `d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`

Runtime SHA256: `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`

执行进度：12/12；重复缓存检查 3。状态：`{"success": 7, "rejected": 5}`。

| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |
|---|---|---|---|---|---|---|---|---|
| sub-iterator | 0 | plain | [success](sub-iterator-O0-plain/record.json) | None/None | N/A |  | 1.631 | not observed |
| sub-iterator | 0 | sub | [success](sub-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 31.983 | 1.24 |
| sub-iterator | 0 | sub repeat | [success](sub-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 28.944 | 1.24 |
| sub-iterator | 0 | sub-bcf-fla | [rejected](sub-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.828 | 99.456 |
| arithmetic-iterator | 0 | plain | [success](arithmetic-iterator-O0-plain/record.json) | None/None | N/A |  | 1.639 | not observed |
| arithmetic-iterator | 0 | sub | [success](arithmetic-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 32.29 | 1.289 |
| arithmetic-iterator | 0 | sub repeat | [success](arithmetic-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 29.112 | 1.289 |
| arithmetic-iterator | 0 | sub-bcf-fla | [rejected](arithmetic-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.93 | 83.552 |
| condition | 0 | plain | [success](condition-O0-plain/record.json) | None/None | N/A |  | 1.618 | not observed |
| condition | 0 | sub | [success](condition-O0-sub/record.json) | None/None | False | {'sub': 1} | 31.848 | 1.196 |
| condition | 0 | sub repeat | [success](condition-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 28.865 | 1.196 |
| condition | 0 | sub-bcf-fla | [rejected](condition-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.547 | 64.953 |
| static-loop | 0 | plain | [success](static-loop-O0-plain/record.json) | None/None | N/A |  | 1.276 | not observed |
| static-loop | 0 | sub | [rejected](static-loop-O0-sub/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 17.523 | 2.386 |
| static-loop | 0 | sub-bcf-fla | [rejected](static-loop-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 17.658 | 110.249 |

每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。

内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。

plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。
