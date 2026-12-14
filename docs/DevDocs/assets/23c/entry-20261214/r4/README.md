# 23C R4 实际证据（1B 本地收尾）

23C-1C HTTP 产品修复与验证见 [Windows HTTP 1C](windows-http-1c/README.md)、[WSL HTTP 1C](linux-http-1c/README.md)。保留全部 1B 失败证据，不以 1C 探针 complete 关闭 R4。现场续跑差异见 [WSL 现场说明](linux-1b/continuation-observation.md)；[macOS 1B 设计](macos-1b.md) 仍待真机。

23C-1D 新增 macOS product-arm64 的 HTTP CLI dispatch 入口，设计、预期 artifact 与本地合同检查见 [macos-http-1d.md](macos-http-1d.md)。该 workflow 变更需中枢 commit/push 后手动 dispatch；当前没有 macOS 运行证据。

1B 最终复核见 [Windows README / matrix](windows-1b/README.md)、[WSL README / matrix](linux-1b/README.md)。Windows clang/linker 有效变体成功闭环；CRT 预期坏材料真实链接拒绝；HTTP plain 成功、混淆链接 failed（[根因](windows-http-1b/README.md)）；RTTI/EH not_run。历史 JSON 和历史 matrix 不覆盖，续跑与复核单列，不能把历史 complete 或本轮汇总当作 R4 关闭。

构造方法先见[design.md](design.md)。本批仅23分支、受信本地，不commit/push、不发布，不签收23B。23C-0 macOS run49257872822/ffeaa0df的107条、32混淆成功/resource36是历史入口，不覆盖本批材料变体。

脚本probe-material-cli.py使用实际TypeScript CLI；不是旧probe-material-cache.py协议证据。build-candidates.py仅改git archive隔离快照的manifest，以匹配新材料摘要重建核心。每候选保存清单/核心/材料SHA、原始CLI和EXE运行结果、内嵌身份。core_sha进入身份使跨核心miss有混杂，不能声称只因材料变化；恢复严格使用保存的原核心字节。候选副本不覆盖固定SDK/插件。大EXE/SDK不入回执。

已完成Windows和WSL Runtime归档未用成员变化：基线miss/repeat hit、variant成功miss/repeat hit、原归档恢复hit，逐字运行相同。Windows接纳摘要crash插件真实CLI OBF005/obfuscation；注册缺失OBF004/obfuscation；非法IR由verify导致实际进程abort，OBF005/obfuscation（不能擅称OBF006）。这些匹配manifest进入opt，不是digest预检失败；旧EXE/无新IR/无成功缓存断言通过。未对后台子工具调用做系统追踪，只能证明未发布，不能冒称直接观测backend未调用。

事务：Windows实际锁定输出失败、解锁恢复、输出为目录失败；Windows/WSL残留staging下成功及双CLI同输出缓存路径成功。残留目录保持，不能称垃圾回收；缓存路径并发不代表冷构建竞争/精确kill。不可写ACL、精确发布前后kill、隔离VM断电未执行。

1A control 不使用 HTTP；1B 已另用实际 HTTP 组件语料，plain 成功但混淆失败，尚无有效 HTTP 身份闭环。源码/补丁固定常量本批 not_run。1B 有真实坏 CRT 归档链接失败，但不等于真实 ABI/CRT/RTTI/EH 全类别覆盖；RTTI/EH 未完成插件构建/加载，架构候选单列，不把 digest 拒绝替代。macOS 仅 1B 设计，不真机。

1B 以 windows-1b/review-matrix.json、linux-1b/review-matrix.json 与其引用的原始摘要为准；complete 表示该脚本执行完，不等于完整 R4 或发布验收。success/rejected/failed/not_run 分别列。
