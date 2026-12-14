# linux 1B 测试证据汇总

最终复核以本文件及 [review-matrix.json](review-matrix.json) 为准；历史 matrix 保留原样，其中 failed/complete 仅描述当次执行。所有原始 JSON 未覆盖。complete 不等于 R4 关闭。

| 子项 | 最终状态 | 证据 |
|---|---|---|
| clang | success | [clang.json](clang.json), [clang-restored.json](clang-restored.json) |
| linker | success | [linker.json](linker.json), [linker-restored.json](linker-restored.json), [linker-restored-verified.json](linker-restored-verified.json) |
| crt | failed | [crt.json](crt.json) |
| http | not_run |  |
| rtti/eh/abi | not_run |  |

success 指真实 CLI 成功及运行语义相等；rejected 指预期坏材料被接纳后真实构建失败且保护断言通过；failed 指仍有真实构建失败或测试中断；not_run 指未完成有效实测。

核心重编会改变 core SHA，属于身份混杂因素，不能声称 miss 仅由材料变化导致。恢复使用原核心字节。成功项运行 stdout 为 `0\n0\n1\n1\n`、stderr 为空、exit=0；失败项没有可运行的新 EXE，其输出记为未生成。成功项旧 EXE/无 IR/无缓存失败保护断言为 N/A，不能从成功推断失败保护。

## SHA、运行与缓存逐条复核

### clang

base core SHA256: `e88c892aa723f3d86f55473b387371b13df106c670ccc99b3ffad38fcd88a74d`

base manifest SHA256: `d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`

variant manifest SHA256: `a4ad19d71f8e72609b3684b4255345b3d145cc07aea2e65e722621fab783c52b`

变更材料 clang：`/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/clang-23` SHA `b0cf2d916e613e3124365d6ccfedab404333c2c07f5767d8a1156192ce876b2e` → `/root/23c1b-paired/clang-sdk/bin/clang-23` SHA `8d1ff94b142180d16c666432c84b589b89f9b9f5ab5ad798b0d0880b2218a138`

材料 clang: base `b0cf2d916e613e3124365d6ccfedab404333c2c07f5767d8a1156192ce876b2e` → variant `8d1ff94b142180d16c666432c84b589b89f9b9f5ab5ad798b0d0880b2218a138`

原始 [clang.json](clang.json) SHA256 `dbccb677219c155ab9a08ecbcc493dd268e647a9f87f72487d6616fc55c19584`；core `08ea7b2132efdeff96b85ac17d2e6fdfde81ea3ceb382ef5f3035e8221a1c9cf`；runtime `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| clang-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-initial | 0 / None / None | False | 1c255aca27cea721ea34e5aa7cee73f4d2775ca23f81301db3768423a5918b7a | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-repeat | 0 / None / None | True | 1c255aca27cea721ea34e5aa7cee73f4d2775ca23f81301db3768423a5918b7a | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [clang-restored.json](clang-restored.json) SHA256 `e94fea7e61007a4f844bb645d31c95661ba88521a1c92f912290d3d592e8c0c8`；core `e88c892aa723f3d86f55473b387371b13df106c670ccc99b3ffad38fcd88a74d`；runtime `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| clang-restored-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-restored-initial | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| clang-restored-repeat | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

### linker

base core SHA256: `e88c892aa723f3d86f55473b387371b13df106c670ccc99b3ffad38fcd88a74d`

base manifest SHA256: `d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`

variant manifest SHA256: `97259b15c85963071231bb2f3a83cc080bf107655ab6948bc97f6a44d3524f91`

变更材料 linker：`/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/ld.lld` SHA `ea939b4ca95599ad991cb6fe976ec3c63815ef719ac1956681cb7eda5ebfe668` → `/root/23c1b-paired/linker-sdk/bin/ld.lld` SHA `1bca1936d39326fbd8d1d58231d7206b661b37ccbe49f3d16d17999179909f24`

材料 linker: base `ea939b4ca95599ad991cb6fe976ec3c63815ef719ac1956681cb7eda5ebfe668` → variant `1bca1936d39326fbd8d1d58231d7206b661b37ccbe49f3d16d17999179909f24`

原始 [linker.json](linker.json) SHA256 `d6b4fbf2bc3c0ee41f18fd1716af025d1b1129910a9a280d8364660d721faff9`；core `3bf8a3246ad958460f9abf465821dc755ce7f19989e27bda13d8d436c3434bb2`；runtime `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| linker-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-initial | 0 / None / None | False | 1f4abf957fe70459d88815b6a740d13815d9d232d21caceeb04bd12770466b18 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-repeat | 0 / None / None | True | 1f4abf957fe70459d88815b6a740d13815d9d232d21caceeb04bd12770466b18 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [linker-restored.json](linker-restored.json) SHA256 `ad3e4245085e9ea3f981ec43c882d10ff7961eaed329c74c2d097d6edbf6ac0a`；core `e88c892aa723f3d86f55473b387371b13df106c670ccc99b3ffad38fcd88a74d`；runtime `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| linker-restored-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-initial | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-repeat | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

原始 [linker-restored-verified.json](linker-restored-verified.json) SHA256 `48bcff733767fdfbe811ec7d6f03b872419689553f2915f9c25b1be5a064a82c`；core `e88c892aa723f3d86f55473b387371b13df106c670ccc99b3ffad38fcd88a74d`；runtime `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`；complete=True。

| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |
|---|---|---|---|---|---|
| linker-restored-verified-plain | 0 / None / None | N/A | 未记录/未生成 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-verified-initial | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |
| linker-restored-verified-repeat | 0 / None / None | True | 45e3ac66310f41ff3824f98b1ccbaa2de0d7fce6857b740fe46511d4597d03c8 | 300a300a310a310a /  / 0 | N/A / N/A / N/A |

## 日志与边界

本目录的 `*-build.*.log`、`*-plan.*.log`、`*-cli.*.log` 与各 JSON 是原始构建/链接选择/CLI 证据。完整文件 SHA 索引见 [evidence-index.json](evidence-index.json)。

交接称 linker-restored 只有两条，但本轮开始时原始 JSON 已为三条且 complete=true，initial/repeat 都 hit，EXE SHA 相同；没有覆盖它。额外 CLI 复核见 linker-restored-verified.json（如存在）。

CRT 仅保留实际失败和探针中止，不把不完整断言升级为 rejected。

仍缺：有效 HTTP；真实 ABI/CRT/RTTI/EH 全部类别（现有 CRT 坏归档不等于完整类别）；精确发布前后 kill/断电；macOS 1B 真机。无 commit/push/发布。
