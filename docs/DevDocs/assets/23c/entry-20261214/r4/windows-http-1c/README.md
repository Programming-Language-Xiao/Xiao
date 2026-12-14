# windows HTTP 23C-1C

本批修复固定混淆链接的 HTTP 系统输入；不改 Runtime/ABI，不发布、不 commit/push。1B 失败记录保留在相邻 1B 目录。complete 仅为探针完成，不等于 R4 关闭。

## 清单与身份

新增可选 `http_link_inputs`（默认空）。仅含 http 组件的模块逐项校验绝对路径、require_immutable、共享预算 bind_budget（原生/脚本/TAPI），按清单顺序追加到 native/普通显式输入之后，写入 `runtime_link_inputs.http_inputs`。发布前用同函数复核，内容进入身份/缓存键；非 HTTP 不新增该键或参数。

固定 HTTP 系统输入：`D:/Program Files/Microsoft Visual Studio/18/Community/VC/Tools/MSVC/14.52.37025/lib/x64/oldnames.lib`、`D:/Windows Kits/10/Lib/10.0.28000.0/um/x64/iphlpapi.lib`

清单 SHA256：`44eacb3eb233a91f1d8b46a8c4ea956f274e8d30f766ab3cab49f4897e9eedfd`；完整内容见 [compiled-manifest.json](compiled-manifest.json)。Windows 保留 /NODEFAULTLIB，不恢复按名链接。

## 实际 CLI

[summary.json](summary.json)：complete=True；原始 CLI 与运行日志为各 case 的 stdout/stderr/run 文件。

| case | CLI exit | cache_hit | HTTP archive SHA256 | EXE SHA256 | runtime exit |
|---|---|---|---|---|---|
| plain | 0 | N/A | 9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1 | 07876d96e4be3c40ec56ff78c9b7431a74294007b6dd4d8484e1a7b74bbb089e | 3 |
| base | 0 | False | 9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1 | f0c4c4adc544c2ca07792738ee1c3b4876c735da27f4db26f33c320ed2083e0f | 3 |
| base-repeat | 0 | True | 9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1 | f0c4c4adc544c2ca07792738ee1c3b4876c735da27f4db26f33c320ed2083e0f | 3 |
| http-variant | 0 | False | 9fb4aa7f613539e83dfdd38fc5396f65818c125be3c34bd8891b7d448ba973da | 44090bd1d3d39a13616e4be3388c1750f4d8c95ab9b8091178386c69e3f5a9cf | 3 |
| http-repeat | 0 | True | 9fb4aa7f613539e83dfdd38fc5396f65818c125be3c34bd8891b7d448ba973da | 44090bd1d3d39a13616e4be3388c1750f4d8c95ab9b8091178386c69e3f5a9cf | 3 |
| restored | 0 | True | 9827bed910cae21e2b91b007df4313fc12aea36fb56d6a097162f111eae546a1 | f0c4c4adc544c2ca07792738ee1c3b4876c735da27f4db26f33c320ed2083e0f | 3 |

核心 SHA256：`482b1d02d7d9253ed0eb6f66fa673224a10d03af29c1e4351ba44696482e32a6`；Runtime SHA256：`359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`。每条 manifest/core/archive/runtime 摘要均见原始 summary。

所有运行须与 plain 的 stdout/stderr/exit 逐字一致；stdout 为 `0\n0\n1\n1\n`，stderr 为 HTTP_TIMEOUT，exit=3。身份回读保存在 `*.identity.json`；断言同时覆盖 http 组件、HTTP 归档 SHA 和所有新增 HTTP 系统输入 SHA。归档变体为实际追加未使用原生成员，不是替换摘要。

## 非 HTTP 回归与检查

[quick.json](quick.json)：complete=True，records=17；使用全新独立工作目录/缓存，未放宽普通 quick 17 项断言。

[audit.json](audit.json)：{"http_complete": true, "http_cases": 6, "quick_complete": true, "quick_cases": 17, "non_http_link_identity_equal_1b": true, "non_http_tool_identity_equal_1b": true, "non_http_http_inputs_absent": true, "core_sha_changed_expected": true, "extra_http_inputs": 2, "r4_closed": false, "release_authorized": false}。非 HTTP 工具身份和 runtime_link_inputs 与 1B 完全相等；核心重编使 core SHA/整体缓存键变化，不声称跨核心 EXE/缓存键不变。完整普通产物身份见 quick-identities.json。

| command | status | exit |
|---|---|---|
| [clippy.command.json](clippy.command.json) | success | 0 |
| [core-build.command.json](core-build.command.json) | success | 0 |
| [docs-final.command.json](docs-final.command.json) | success | 0 |
| [docs-retry.command.json](docs-retry.command.json) | success | 0 |
| [docs.command.json](docs.command.json) | failed | 1 |
| [fmt-final.command.json](fmt-final.command.json) | success | 0 |
| [fmt.command.json](fmt.command.json) | success | 0 |
| [http-cli.command.json](http-cli.command.json) | success | 0 |
| [python-syntax.command.json](python-syntax.command.json) | success | 0 |
| [quick-cli.command.json](quick-cli.command.json) | success | 0 |
| [rust-libraries.command.json](rust-libraries.command.json) | success | 0 |
| [ts-git-clean-path.command.json](ts-git-clean-path.command.json) | success | 0 |
| [ts-git-msys-path.command.json](ts-git-msys-path.command.json) | failed | 1 |
| [ts-tests-clean-path.command.json](ts-tests-clean-path.command.json) | success | 0 |
| [ts-tests-real-git.command.json](ts-tests-real-git.command.json) | failed | 1 |
| [ts-tests-retry.command.json](ts-tests-retry.command.json) | failed | 1 |
| [ts-tests.command.json](ts-tests.command.json) | failed | 1 |
| [typescript.command.json](typescript.command.json) | success | 0 |
| [usedocs.command.json](usedocs.command.json) | success | 0 |

原始检查日志按 command label 保存，首次失败及后续复核均保留；构建 jobs=2，Windows/WSL 串行。

TS 最终不是全绿：真实 Git 路径全套为 311 pass / 5 skip / 1 fail，唯一残余为既有 git 冷启动 timeout；MSYS 路径独立复核也返回 git timeout。TS 首次 13 项失败，临时进程级 PSExecutionPolicyPreference=Bypass 解决了 PowerShell 12 项；首个精简 PATH 全套为 311 pass / 6 skip / 0 fail，其中 Git 路径错误导致冷启动额外 skip，不能冒称冷启动已通过。详见 environment-followup.json、ts-tests-real-git 与 ts-git-msys-path 日志。未改测试断言/系统持久策略。文档首次失败为两份历史页面缺入链，补 R4 索引后通过。

## macOS 与未覆盖

prepare-macos-product.py 在 SDK libresolv.tbd 存在时登记为 HTTP 专用输入，否则留空；沿用现有 TAPI 内容/系统 dylib 信任边界，不恢复按名查找。本轮未 dispatch，macOS HTTP 与 quick 真机待 CI。

仍缺真实 ABI/CRT/RTTI/EH 全类别、精确发布前后 kill/断电、macOS 1B 真机；本地 HTTP 闭环不关闭 R4。RTTI/EH 本轮未重编/加载。HTTP 身份仍受既有受信本地/尽力路径保护假设约束，未升级为不可变执行证明。

临时材料清理如有执行，见 cleanup.json；保留原始 JSON/日志/身份及材料 SHA。
