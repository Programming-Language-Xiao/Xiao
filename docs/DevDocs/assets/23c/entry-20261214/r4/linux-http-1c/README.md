# linux HTTP 23C-1C

本批修复固定混淆链接的 HTTP 系统输入；不改 Runtime/ABI，不发布、不 commit/push。1B 失败记录保留在相邻 1B 目录。complete 仅为探针完成，不等于 R4 关闭。

## 清单与身份

新增可选 `http_link_inputs`（默认空）。仅含 http 组件的模块逐项校验绝对路径、require_immutable、共享预算 bind_budget（原生/脚本/TAPI），按清单顺序追加到 native/普通显式输入之后，写入 `runtime_link_inputs.http_inputs`。发布前用同函数复核，内容进入身份/缓存键；非 HTTP 不新增该键或参数。

固定 HTTP 系统输入：空；本次 Linux 实际链接无需额外系统库。

清单 SHA256：`d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`；完整内容见 [compiled-manifest.json](compiled-manifest.json)。Windows 保留 /NODEFAULTLIB，不恢复按名链接。

## 实际 CLI

[summary.json](summary.json)：complete=True；原始 CLI 与运行日志为各 case 的 stdout/stderr/run 文件。

| case | CLI exit | cache_hit | HTTP archive SHA256 | EXE SHA256 | runtime exit |
|---|---|---|---|---|---|
| plain | 0 | N/A | f66f093e46812a6a860e54a8db8e0453507c6d08c08daa6c6577dc71a6fdeb02 | c0caebf507c9fd8b69ce99546ae85b225dc51fe82f0a26408b073a333df7c97c | 3 |
| base | 0 | False | f66f093e46812a6a860e54a8db8e0453507c6d08c08daa6c6577dc71a6fdeb02 | ff8e861c543f09d0f113a32825b61218a0129b2ed0ac2ab6c54ac643dfaefe84 | 3 |
| base-repeat | 0 | True | f66f093e46812a6a860e54a8db8e0453507c6d08c08daa6c6577dc71a6fdeb02 | ff8e861c543f09d0f113a32825b61218a0129b2ed0ac2ab6c54ac643dfaefe84 | 3 |
| http-variant | 0 | False | 71d1e12561eb8b54d72853e5ee88c0e8bb62d952fd3c71b1f2cc0113b9170930 | 1c84d1b070f20d7beb7a56b8228f4a6de7859dd0d93f6c113e67a1a2c423cf14 | 3 |
| http-repeat | 0 | True | 71d1e12561eb8b54d72853e5ee88c0e8bb62d952fd3c71b1f2cc0113b9170930 | 1c84d1b070f20d7beb7a56b8228f4a6de7859dd0d93f6c113e67a1a2c423cf14 | 3 |
| restored | 0 | True | f66f093e46812a6a860e54a8db8e0453507c6d08c08daa6c6577dc71a6fdeb02 | ff8e861c543f09d0f113a32825b61218a0129b2ed0ac2ab6c54ac643dfaefe84 | 3 |

核心 SHA256：`92ef22ed3bd3abed36bce73c8fdcd850da8ed32e07c57db15a44ded901ee85ec`；Runtime SHA256：`f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`。每条 manifest/core/archive/runtime 摘要均见原始 summary。

所有运行须与 plain 的 stdout/stderr/exit 逐字一致；stdout 为 `0\n0\n1\n1\n`，stderr 为 HTTP_TIMEOUT，exit=3。身份回读保存在 `*.identity.json`；断言同时覆盖 http 组件、HTTP 归档 SHA 和所有新增 HTTP 系统输入 SHA。归档变体为实际追加未使用原生成员，不是替换摘要。

## 非 HTTP 回归与检查

[quick.json](quick.json)：complete=True，records=17；使用全新独立工作目录/缓存，未放宽普通 quick 17 项断言。

[audit.json](audit.json)：{"http_complete": true, "http_cases": 6, "quick_complete": true, "quick_cases": 17, "non_http_link_identity_equal_1b": true, "non_http_tool_identity_equal_1b": true, "non_http_http_inputs_absent": true, "core_sha_changed_expected": true, "extra_http_inputs": 0, "r4_closed": false, "release_authorized": false}。非 HTTP 工具身份和 runtime_link_inputs 与 1B 完全相等；核心重编使 core SHA/整体缓存键变化，不声称跨核心 EXE/缓存键不变。完整普通产物身份见 quick-identities.json。

| command | status | exit |
|---|---|---|
| [clippy.command.json](clippy.command.json) | success | 0 |
| [core-build.command.json](core-build.command.json) | success | 0 |
| [http-cli-fixed-path.command.json](http-cli-fixed-path.command.json) | success | 0 |
| [http-cli-timeout-server.command.json](http-cli-timeout-server.command.json) | failed | 1 |
| [http-cli.command.json](http-cli.command.json) | failed | 1 |
| [quick-cli.command.json](quick-cli.command.json) | success | 0 |
| [rust-libraries.command.json](rust-libraries.command.json) | success | 0 |

原始检查日志按 command label 保存，首次失败及后续复核均保留；构建 jobs=2，Windows/WSL 串行。

探针先遇到 Linux 关闭端口返回 HTTP_CONNECT_FAILED、随后遇到 base 输出与材料目录同名。两次原始结果保存在 initial-closed-port/、initial-output-collision/；详见 probe-followup.json。修正为可选本地 TCP 无响应超时夹具和统一 .exe 输出名，仍严格要求 HTTP_TIMEOUT 及逐字输出比较，未放宽任何断言。最终使用全新工作区。

## macOS 与未覆盖

prepare-macos-product.py 在 SDK libresolv.tbd 存在时登记为 HTTP 专用输入，否则留空；沿用现有 TAPI 内容/系统 dylib 信任边界，不恢复按名查找。本轮未 dispatch，macOS HTTP 与 quick 真机待 CI。

仍缺真实 ABI/CRT/RTTI/EH 全类别、精确发布前后 kill/断电、macOS 1B 真机；本地 HTTP 闭环不关闭 R4。RTTI/EH 本轮未重编/加载。HTTP 身份仍受既有受信本地/尽力路径保护假设约束，未升级为不可变执行证明。

临时材料清理如有执行，见 cleanup.json；保留原始 JSON/日志/身份及材料 SHA。
