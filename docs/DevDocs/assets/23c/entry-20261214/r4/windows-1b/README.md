# windows 1B 测试证据汇总

最终复核以本文件及 [review-matrix.json](review-matrix.json) 为准；历史 matrix 保留原样，其中 failed/complete 仅描述当次执行。所有原始 JSON 未覆盖。complete 不等于 R4 关闭。

| 子项 | 最终状态 | 证据 |
|---|---|---|
| clang | success | [clang.json](clang.json), [clang-resumed.json](clang-resumed.json), [clang-restored.json](clang-restored.json) |
| linker | success | [linker-retry.json](linker-retry.json), [linker-restored.json](linker-restored.json) |
| crt | rejected | [crt-confirmed.json](crt-confirmed.json) |
| runtime (1A inherited) | success | [../windows-runtime-variant.json](../windows-runtime-variant.json) |
| http | failed | [../windows-http-1b/summary.json](../windows-http-1b/summary.json) |
| rtti | not_run | [../rtti-eh/status.json](../rtti-eh/status.json) |
| eh | not_run | [../rtti-eh/status.json](../rtti-eh/status.json) |
| abi | not_run |  |

success 指真实 CLI 成功及运行语义相等；rejected 指预期坏材料被接纳后真实构建失败且保护断言通过；failed 指仍有真实构建失败或测试中断；not_run 指未完成有效实测。

核心重编会改变 core SHA，属于身份混杂因素，不能声称 miss 仅由材料变化导致。恢复使用原核心字节。成功项运行 stdout 为 `0\n0\n1\n1\n`、stderr 为空、exit=0；失败项没有可运行的新 EXE，其输出记为未生成。成功项旧 EXE/无 IR/无缓存失败保护断言为 N/A，不能从成功推断失败保护。

## SHA、运行与缓存逐条复核

### clang

base core SHA256: `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`

base manifest SHA256: `4bb620f6cdb40ef59dd1f91f6be9f642bacf08886ec79cab51995671c5a33078`

variant manifest SHA256: `c01ee2885ac83d6a0d73b1045864aeeeed8561652343ae989e28ffb47d5b13c8`

变更材料 clang：`D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/bin/clang.exe` SHA `91be9fca29b5750b4e407f530cc81b4f29783721a1818fdd14a288c78ef164d8` → `D:\Temp\23c1b-paired\clang-sdk\bin\clang.exe` SHA `100c0ead75a31f2b0c8fe418989ba2dd264e3db06057aa42516fce50cc5886fb`

材料 clang: base `91be9fca29b5750b4e407f530cc81b4f29783721a1818fdd14a288c78ef164d8` → variant `100c0ead75a31f2b0c8fe418989ba2dd264e3db06057aa42516fce50cc5886fb`

材料 dependency: base `ce0a8ad442a1fadeeb84b9e245bdfe4612805b027e419c8acb7cadcfcdb533a7` → variant `daf94a42cc9c0ef52d98235243db4c1f41744b4bac5785ff289d8e6df3ad3d84`

原始 [clang.json](clang.json) SHA256 `77cc971975241642fd0f38e2ef96d697cd6f404f989d47f2af9320095c1989b4`；core `c9c12e3b1192b02c08a35017c4193d91136ecc349f8e44c00e2b9789c7cb3c97`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=False。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| clang-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-initial | 0 / None / None | False | 200d0ed99f7f9c5708f7ecd6ba6d744fe848bb6050e6b7811be472de4a073420 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [clang-resumed.json](clang-resumed.json) SHA256 `da8451d527d8dbccdffe4fba4a3f36fe9b29fdcf84ea61476e12f6b794156c32`；core `c9c12e3b1192b02c08a35017c4193d91136ecc349f8e44c00e2b9789c7cb3c97`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| clang-resumed-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-resumed-initial | 0 / None / None | True | 200d0ed99f7f9c5708f7ecd6ba6d744fe848bb6050e6b7811be472de4a073420 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-resumed-repeat | 0 / None / None | True | 200d0ed99f7f9c5708f7ecd6ba6d744fe848bb6050e6b7811be472de4a073420 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [clang-restored.json](clang-restored.json) SHA256 `2b4a16d1e64d5ccc6426ac1f1a124d6c9b999786216d0a87161109806fca1918`；core `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| clang-restored-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-restored-initial | 0 / None / None | True | 071bbc5e262749d8a63a7c210bd0d92871417fa745bc12822c0a55f299669d3b | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-restored-repeat | 0 / None / None | True | 071bbc5e262749d8a63a7c210bd0d92871417fa745bc12822c0a55f299669d3b | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

### linker

base core SHA256: `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`

base manifest SHA256: `4bb620f6cdb40ef59dd1f91f6be9f642bacf08886ec79cab51995671c5a33078`

variant manifest SHA256: `7c957534d9e055975ed0a776fbf99c5525f0419753d25dda5e90c6bc4e0d53f0`

变更材料 linker：`D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/bin/lld-link.exe` SHA `2e75d9e8845917c36f73233d0fc6b3f7fca6d6e0423ed452dc54ede81feb9a6c` → `D:\Temp\23c1b-paired\linker-sdk\bin\lld-link.exe` SHA `27c4a9ecb33114d8addafbb9307392a1a4a27c2f2a3e41033786081c8aa7e8f2`

材料 linker: base `2e75d9e8845917c36f73233d0fc6b3f7fca6d6e0423ed452dc54ede81feb9a6c` → variant `27c4a9ecb33114d8addafbb9307392a1a4a27c2f2a3e41033786081c8aa7e8f2`

材料 dependency: base `ce0a8ad442a1fadeeb84b9e245bdfe4612805b027e419c8acb7cadcfcdb533a7` → variant `daf94a42cc9c0ef52d98235243db4c1f41744b4bac5785ff289d8e6df3ad3d84`

原始 [linker-retry.json](linker-retry.json) SHA256 `1e6e1655e3056f84f47a37b2cb35b82583bad4ecc0b0ef79558046a36c05b1fb`；core `22c21142a7e392b11b4176989a3b66a54cae1c650fffb86e41dec6dd7c0f9851`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| linker-retry-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-retry-initial | 0 / None / None | False | a5653a397dd64a779ba5b95e6034256c007c6c0b262a9514778376dbf0918a6c | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-retry-repeat | 0 / None / None | True | a5653a397dd64a779ba5b95e6034256c007c6c0b262a9514778376dbf0918a6c | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [linker-restored.json](linker-restored.json) SHA256 `71a3680105f5560c26a8d2c821ad8146f4e8d47b1e90f38b123f0db6df59aff3`；core `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| linker-restored-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-initial | 0 / None / None | True | 071bbc5e262749d8a63a7c210bd0d92871417fa745bc12822c0a55f299669d3b | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-repeat | 0 / None / None | True | 071bbc5e262749d8a63a7c210bd0d92871417fa745bc12822c0a55f299669d3b | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

### crt

base core SHA256: `a1799fb05f9faed9a5bd34d28f7a056c0bd99fd1abce6c61853a076598ba6559`

base manifest SHA256: `4bb620f6cdb40ef59dd1f91f6be9f642bacf08886ec79cab51995671c5a33078`

variant manifest SHA256: `812b663ebdbb10a8191f6f834d8d622fd6311e243a86e92d918601c0d9fce31c`

变更材料 system-library：`D:/Windows Kits/10/Lib/10.0.28000.0/ucrt/x64/ucrt.lib` SHA `7ef4eac926bf597d2f243f16cdfed7e0db22cb3ca34a1d7e088a84c994a03d66` → `D:\Temp\23c1b-paired\empty-ucrt.lib` SHA `f0a17a43c74d2fe5474fa2fd29c8f14799e777d7d75a2cc4d11c20a6e7b161c5`

材料 dependency: base `ce0a8ad442a1fadeeb84b9e245bdfe4612805b027e419c8acb7cadcfcdb533a7` → variant `daf94a42cc9c0ef52d98235243db4c1f41744b4bac5785ff289d8e6df3ad3d84`

原始 [crt-confirmed.json](crt-confirmed.json) SHA256 `1257d3de582829ff6725896055532d17338f859d6eabae3fc9ff8a9e95cf9c64`；core `bbd699b5f9b7c51c18b349e778208ee5860cf6c5cf9f979e90614580cf42d011`；runtime `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| crt-confirmed-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| crt-confirmed | 2 / X11-PROTOCOL-007 / build | N/A | 未记录/未生成 | 未生成 / 未生成 / N/A | True / True / True |

## 日志与边界

本目录的 `*-build.*.log`、`*-plan.*.log`、`*-cli.*.log` 与各 JSON 是原始构建/链接选择/CLI 证据。完整文件 SHA 索引见 [evidence-index.json](evidence-index.json)。

补存的实际 CLI stdout/stderr、身份回读见 `captured-cli/`；历史 clang JSON 省略 response/argv，未伪造补齐。clang.json 仅 initial 成功，续跑由 clang-resumed.json 衔接；linker.json 的环境探测失败由 linker-retry.json 取代最终结果，历史失败仍保留。

CRT：crt-confirmed.json 的 X11-PROTOCOL-007/build 为匹配 manifest 后真实链接失败，旧 EXE 保持、无新 IR/成功缓存。原 crt.json/旧 matrix 的 failed 是探针错误码白名单断言，不能替代最终 confirmed 证据。独立 CRT 符号诊断见 crt-symbol-diagnostic.json / crt-symbol-link.stderr.log，不等同真实 ABI 全类别覆盖。

HTTP 归档与当前 release 构建字节相同，plain 成功；混淆失败原因与真实 linker 命令详见 [HTTP 诊断](../windows-http-1b/README.md)。HTTP miss/hit/恢复与内嵌 HTTP 摘要闭环均未完成。

RTTI/EH：[状态与原因](../rtti-eh/README.md)，未完成真实插件构建/加载，标 not_run。

仍缺：有效 HTTP；真实 ABI/CRT/RTTI/EH 全部类别（现有 CRT 坏归档不等于完整类别）；精确发布前后 kill/断电；macOS 1B 真机。无 commit/push/发布。
