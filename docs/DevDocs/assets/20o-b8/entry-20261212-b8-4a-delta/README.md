# B8-4A-DELTA 独立安全差异复审

结论：**实现差异可接受，冻结发布签收阻断**。新增实现漏洞 0；发现 2 项低危证据问题，其中 1 项属于冻结必测缺证，按 §八阻断发布。本报告不授权发布，也不替代原审。

## 身份与方法

只审 `3f713662..0ec4e89d`。完整提交、tree、原始 Git 字节 SHA-256 见 [identity.json](logs/identity.json)，逐项结果见 [review.json](review.json)。工作区 HEAD 晚于目标，指定产品、锁、门禁源码按目标 Git 对象检查；HEAD 与目标的差异均在既有 CI 运维证据目录。阅读原审 README/review/identity、冻结 §八、4C README/signoff/旧 rustsec-summary、当前锁与三个 B8 门禁。未修改产品、测试、契约、锁、registry，未 commit/push。

这是独立复审会话；不属于第三方认证。安全判断来自代码路径、feature、锁和工件身份检查，功能测试成功只作为对应覆盖的证据。

## 逐项结论

1. **双锁通过。** 只有 serde、serde_core、serde_derive 1.0.229→1.0.230 与 serde_json 1.0.151→1.0.157 的版本/摘要变化；无包增删、无传递依赖边变化。在线重新读取官方 sparse index，双锁合计 94 个不同 registry 包全部摘要相符、yanked 0，见 [官方索引复核](logs/official-index.json)。本会话复用已安装的 cargo-audit 对两锁重新扫描，均退出 0、漏洞 0、warnings 空、ignore 空，数据库 `9af89d8d`。旧 `supply/rustsec-summary.json` 记录的是升级前 3 个公告与撤回项，不是新锁零结果；FIX 及本次扫描才是升级后结果。公告 0649/0650 修复下界 1.0.157，0659 下界 1.0.156；新锁满足。见 [锁差异](logs/lock-delta.json)、[当前 core 扫描](logs/audit-core.json)、[benchmark 扫描](logs/audit-benchmarks.json)。
2. **peer 钩子通过。** tests 模块、host observation 导入和两处 reported_peer 调用都由 `cfg(test)` 控制。MISMATCH_PEER 在线程局部单次消费，只更改测试 peer 端口；feature 不会自动置 test cfg。release 非测试编译路径无引用。新测试覆盖 dial/checkout 拒绝、零写入、池清退和不发布响应。未在本会话重新编译验证，CI 客户端固定 N10 标记为补充证据。
3. **driver 通过。** 新 b8-evidence 显式启用 optional HTTP 依赖及已有证据支持；默认产品依赖未启用。HTTP archive 环境变量、固定回环 TLS 对端与 VM 包装只在 b3_module_performance 工具中使用。该 feature 是编译期证据能力，并非 cfg(test)，因此证据构建不可作为产品归档；B8 archive 校验显式要求产品 features/core_features 为空，fixture 分别为 b8-evidence/tls-test-support。ABI、Runtime 产品入口和能力检查未改。原有 dev-dependency 的 evidence 合并属于测试图，未新增默认产品激活路径。
4. **CI 有条件接受。** fast/push 保留三平台 B8 产品/fixture 归档、VM/原生教程、ABI、客户端/服务端精确入口及压力。B8 性能与 B3–B7 全量教程/性能移到 full，因此 push success 不代表冻结完整验收。schedule/release 与 dispatch 默认 full 保留全量，矩阵 fail-fast=false，无 continue-on-error；测量/审计退出码向上传递，上传缺文件报错。部分历史上传条件仍为 !cancelled，取消时可能无完整工件，不能用取消 run 签收。fast 的 cargo fetch --locked 仅填充依赖缓存，后续 exact/performance 的 --locked --offline 仍保留。缓存 target 路径修复未改变产品语义。未取得目标拆分后 full 实跑证据，48958840197 是拆分前 workflow。
5. **registry/UseDocs 范围通过，身份表述需更正。** 两项 registry 与 HTTP frontmatter 的 verified 有新锁三平台 B8 教程成功步骤支持；正式页五处相对链接在目标 tree 均存在，见 [链接核对](logs/usedocs-links.json)。该状态仅对应 B8 教程，不证明完整 CLI、全仓 docs 或最终发布。4C 明确保留 Windows CLI 失败及既有 docs 门禁问题。CI API 最终 run 为 attempt 2 success；三平台可下载 B8 工件与内部身份则是 attempt 1，三作业均 success。不能把工件标成 attempt 2 新测量。
6. **已测性能/压力达标，但完整冻结缺一项。** 从 run 48958840197 下载三平台工件，校验 360 份 sample.json 摘要，重算五进程中位数及相邻倍增比。产品源码、双锁、driver、三个 gate 与目标一致，见 [CI 源码比较](logs/ci-source-comparison.json)。CI head 为 265561e，目标 workflow 已变化，不声称同一提交全量实跑。

## 新锁数值

| 平台 | 样本 | 最大相邻倍增比 | 最大新增 RSS 字节 | 宿主调用上界 ms | 取消中位 / 最大 ms |
| --- | --- | --- | --- | --- | --- |
| Windows | 120 | 2.243542 | 10,436,608 | 3.538900 | 0.231 / 0.267 |
| Linux | 120 | 2.372351 | 7,753,728 | 43.094236 | 0.115 / 0.129 |
| macOS | 120 | 2.285368 | 7,258,112 | 2.543834 | 0.258 / 0.632 |

比值按各后端分别核对 VM ≤3、原生 ≤3.5；RSS ≤64 MiB；宿主调用上界 ≤250 ms；取消中位 ≤100 ms、最大 ≤1000 ms，均通过。完整比值见 `logs/*-recalculated.json`，三平台 pressure/verification.json 均 passed。压力矩阵由精确入口覆盖映射而来，不代表持续高并发 DoS。

## 发现与签收建议

- **B8-4A-DELTA-001：低危证据问题，发布阻断。** 三平台 performance.json 明确写 `external_wait_and_entropy_breakdown: not_measured`，采样 transport_wait_ns / HTTPS entropy_ns 为 null。冻结要求外部 DNS/传输与熵单列，绿灯只校验现有倍增/RSS/上界及压力。最小复核：读取任意平台上述字段并对照 b8-performance.py 的 sample/main。宿主端到端上界通过能支持耗时限额，却不能补齐分项测量。需补证或由冻结责任方正式调整验收；本只读复审未代改契约。
- **B8-4A-DELTA-002：低危工件身份差异。** 4C README/signoff 将三平台数据归于 attempt 2；工件名、identity 的 GITHUB_RUN_ATTEMPT 均为 1，job 分别 Windows 150583076258、Linux 150583076301、macOS 150583076437。API 可确认这三个作业 success；最终 attempt 2 的作业记录单独保存。修正引用即可，不使当前锁数值证据失效。

两项均无具名风险签收，本报告不替责任人接受风险。建议接受实现差异审阅结果，先关闭 DELTA-001 再做冻结发布签收，并修正 DELTA-002。

## 未覆盖

本会话未本地重跑 peer 测试、三平台编译或教程；使用原始 CI 采样与静态路径核对。未实跑目标两层 workflow 的 full；未测外部等待/熵分项。继承原审的持续高并发 DoS、外部日志收集器或 OS 级敏感扫描、公网互操作、公共 CA 链正例、应用层 SSRF、宿主失陷及第三方渗透边界。B8 服务端 TLS 不在冻结产品范围。

下载有一次重复 macOS 解包文件已存在错误，后续独立下载完整成功；Linux HTTP Range 尝试未被服务端按预期支持且读中断，最终 gh 完整工件下载成功。只保留指标、身份、固定测试标记及 JSON 回执，未保留下载的可执行文件、正文或密钥材料。证据文件清单与摘要见 logs/evidence-manifest.json。
