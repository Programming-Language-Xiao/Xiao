# windows-investigation semantic matrix

原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。

core SHA256: `482b1d02d7d9253ed0eb6f66fa673224a10d03af29c1e4351ba44696482e32a6`

manifest SHA256: `44eacb3eb233a91f1d8b46a8c4ea956f274e8d30f766ab3cab49f4897e9eedfd`

Runtime SHA256: `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`

执行进度：9/9；重复缓存检查 0。状态：`{"success": 3, "rejected": 6}`。

| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |
|---|---|---|---|---|---|---|---|---|
| sub-minimal | 0 | plain | [success](sub-minimal-O0-plain/record.json) | None/None | N/A |  | 8.016 | not observed |
| sub-minimal | 0 | sub | [rejected](sub-minimal-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.0 | 1.263 |
| sub-minimal | 0 | sub-bcf-fla | [rejected](sub-minimal-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.985 | 87.876 |
| arithmetic | 0 | plain | [success](arithmetic-O0-plain/record.json) | None/None | N/A |  | 8.0 | not observed |
| arithmetic | 0 | sub | [rejected](arithmetic-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.032 | 1.303 |
| arithmetic | 0 | sub-bcf-fla | [rejected](arithmetic-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.282 | 85.187 |
| method | 0 | plain | [success](method-O0-plain/record.json) | None/None | N/A |  | 7.968 | not observed |
| method | 0 | sub | [rejected](method-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.937 | 1.264 |
| method | 0 | sub-bcf-fla | [rejected](method-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.172 | 90.335 |

每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。

内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。

plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。
