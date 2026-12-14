# 23C-1A R4 实际证据（执行中）

构造方法先见[design.md](design.md)。本批仅23分支、受信本地，不commit/push、不发布，不签收23B。23C-0 macOS run49257872822/ffeaa0df的107条、32混淆成功/resource36是历史入口，不覆盖本批材料变体。

脚本probe-material-cli.py使用实际TypeScript CLI；不是旧probe-material-cache.py协议证据。build-candidates.py仅改git archive隔离快照的manifest，以匹配新材料摘要重建核心。每候选保存清单/核心/材料SHA、原始CLI和EXE运行结果、内嵌身份。core_sha进入身份使跨核心miss有混杂，不能声称只因材料变化；恢复严格使用保存的原核心字节。候选副本不覆盖固定SDK/插件。大EXE/SDK不入回执。

已完成Windows和WSL Runtime归档未用成员变化：基线miss/repeat hit、variant成功miss/repeat hit、原归档恢复hit，逐字运行相同。Windows接纳摘要crash插件真实CLI OBF005/obfuscation；注册缺失OBF004/obfuscation；非法IR由verify导致实际进程abort，OBF005/obfuscation（不能擅称OBF006）。这些匹配manifest进入opt，不是digest预检失败；旧EXE/无新IR/无成功缓存断言通过。未对后台子工具调用做系统追踪，只能证明未发布，不能冒称直接观测backend未调用。

事务：Windows实际锁定输出失败、解锁恢复、输出为目录失败；Windows/WSL残留staging下成功及双CLI同输出缓存路径成功。残留目录保持，不能称垃圾回收；缓存路径并发不代表冷构建竞争/精确kill。不可写ACL、精确发布前后kill、隔离VM断电未执行。

HTTP归档需实际选中HTTP组件语料，当前control不使用HTTP，不能靠未使用归档变化冒称覆盖；未执行。源码/补丁固定常量需另立候选来源/审批及代码变化，本批not_run。真实ABI/CRT/RTTI/EH不匹配尚无构造，架构候选单列，不把digest拒绝替代。macOS仅1B设计，不真机。

最终以matrix.json及各原始summary为准；complete表示该脚本执行完，不等于完整R4或发布验收。success/rejected/failed/not_run分别列。
