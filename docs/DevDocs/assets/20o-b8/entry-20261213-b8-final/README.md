# B8 最终汇总与 B9 交接（2026-12-13）

B8 内部收口（可合并/交接）：实现、审阅、三平台 B8 专项证据及两条关键 CI 最终均已通过，按本轮中枢确认更新状态。产品发布未授权，`product_release_authorized=false`。本记录不是星崽新增签收，不修改任何冻结条款。机器记录见 [signoff.json](signoff.json)，实时查询快照见 [ci-snapshot.json](ci-snapshot.json)。

## 契约、实现与签收

| 阶段 | 交付与原始证据 |
| --- | --- |
| B8-0 | [冻结契约](../../../20o-b8-0-freeze.md)、[有条件签收](../entry-20261207-b8-0/signoff.json)；协议/API/限制/能力/错误/教程冻结，原开工阻断不能从历史记录抹去 |
| B8-0A/0B | [依赖候选](../entry-20261207-b8-0a/README.md)、[0B 签收](../entry-20261207-b8-0b/signoff.json)：httparse 1.10.1 + c-ares 13.1.0 静态组合、严格帧/发送预检/三平台可取消 DNS，解除 B8-1 前置 |
| B8-1/2 | [客户端签收](../entry-20261207-b8-1/signoff.json)、[服务端签收](../entry-20261207-b8-2/signoff.json)：有界 HTTP/1.1、超时/取消/池与关闭 drain，附原待补项 |
| B8-3A/B/C | [语言/ABI/VM](../entry-20261208-b8-3a/signoff.json)、[承载](../entry-20261208-b8-3b/signoff.json)、[三平台与门禁](../entry-20261208-b8-3c/signoff.json)，沿用各自签收边界 |
| B8-4A | [原审](../entry-20261209-b8-4a-security/review.json)、[差异复审](../entry-20261212-b8-4a-delta/review.json) 均 pass_with_uncovered；无开放未接受发现。DELTA-001 由星崽 [书面接受](../entry-20261212-b8-4a-delta/acceptance.json)，DELTA-002 closed；不是第三方审计或通用安全保证 |
| B8-4B/4B-2 | [4B](../entry-20261209-b8-4b/verification.json)、[4B-2](../entry-20261209-b8-4b2/signoff.json) 已签收；[schema 2 分项说明](../entry-20261212-b8-4d-fix/README.md) 与 [最终三平台数据](../entry-20261212-b8-4d-fix/ci-48980601612/linux-performance.json) |
| B8-4C | [签收](../entry-20261209-b8-4c/signoff.json)：教程、registry 与依赖审查；历史作业/工件 attempt 更正见 [provenance](../entry-20261212-b8-4d-fix/artifact-provenance.json) |
| B8-4D | 本目录汇总、[B9 交接](b9-handoff.md)、[PR 草稿](pr-description.md)；没有新增发布授权 |

## 三平台、性能、教程与门禁

[full 48980601612](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980601612) head `b2ac7cd1`，attempt 1：macOS job `150652422578`、Windows `150652422856` 成功，Linux `150652422952` 整体失败；三者 B8 教程/压力/性能步骤均 success。三平台 schema 2 performance/pressure JSON 保存在上述最终数据目录。VM/原生 O0/O3、本地隔离教程与压力、五独立进程采样按冻结标准；本次只汇总，不宣称重跑。TLS 内部熵与回环等待包含在保守上界，不能相加或相减推导精确熵成本，也不扣减后再判 ≤250 ms。

[fast 49002545567](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49002545567) head `2875af26`，最终 run success，六作业全 success。macOS [job 150729702764](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49002545567/job/150729702764) attempt 2 单 job 第二次复核成功，说明该 head 的缓冲诊断/DNS 取消清退分支在校验范围内稳定；不宣称根因彻底消除，保留缓冲波动观察。fast 工作区默认测试 40 分钟超时修复已生效。

full 最终 run success：Linux native [重跑 job 150731830395](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980601612/job/150731830395) attempt 2 success，B3-7F `fs/write/2097152/native-o3` 重跑通过，属于历史 flake，未修改阈值/代码；保留 attempt 1 失败，不宣称根因已消除。B5D 本轮通过，不扩展为全部历史问题闭合。full 仍绑定 `b2ac7cd1`，fast 绑定 `2875af26`，不把前者写成当前 head 新跑 full。4C 历史门禁及本机失败保留在原签收中，本批文档检查见 [gates.json](gates.json)。

## 依赖、registry 与 UseDocs

沿用 0B 静态依赖组合与 4C 已签收的 serde/serde_core/serde_derive 1.0.230、serde_json 1.0.157 及双锁 audit 0 回执；本批没有重新扫描依赖或更新锁。原审供给项为回执审查，不冒充独立复扫。

只读核对 [registry](../../../../module-registry.json)：B8 条目 `stdlib.http`、`rust.xiao-runtime-http` 均 verified；[HTTP UseDocs](../../../../UseDocs/library/http.md) frontmatter 为 verified。B8 已登记条目无仍为 planned 的未升级项；正文仍保留历史“教程草案/待中枢签收”表述，本批按只文档状态链接范围不改教程正文。verified 只覆盖已验证 HTTP 范围，不代表发布授权或延期功能升级。

## 失败、重试与未覆盖

- 历史 fast `48980584327` attempt 1/2 失败保留在 [诊断回执](../entry-20261213-b8-flake-buffer/README.md)：指定工件实际 panic 为 resolver 取消计数，不能误写为已证明 server 缓冲根因。
- macOS `b8_2` accepted 缓冲波动另有诊断，仍保持双向合计 ≤524288 字节；历史失败方向值缺失；attempt 2 稳定性复核成功，仍保留波动观察，不宣称缓冲根因已彻底消除。
- 持续 DoS 未执行；有限慢速/限额/压力证据不能替代持续 DoS。
- 服务端 TLS 角色出范围；公网、公共 CA 未覆盖。TLS 证据限本地回环与测试证书，不代表公网互操作认证。
- B3-7F 重跑与 fast macOS 复核均通过，B8 可内部收口（可合并/交接）；B3-7F/macOS 波动观察继续 pending。

## 发布边界

没有 HTTP/2/3、代理、Cookie jar、缓存、自动解压、自动重定向/重试或数据库产品交付。network 能力不是应用 SSRF 沙箱，调用方仍负责目的地址与凭据策略。发布须星崽另行书面授权；本次不提交、不推送、不创建远端 PR、不发布。B9 入口见交接文档，交接不等于批准 B9 产品开工。
