# 原生混淆工具边界

23B-1 工程期职责：固定 23A 工具清单、隔离加载、生效记录校验和边界测试。入口为同级
`obfuscation.rs`；默认关闭，不影响 Runtime ABI 或归档格式。

依赖：`tools.rs` 消费编译进核心的三平台 JSON 清单，校验 SHA256 后才运行外部 opt。
清单是实验探针身份，不是签名产品包，也不证明完整供应链闭包。

23C-1C：可选 `http_link_inputs` 只在模块选择 `http` 组件时启用，按清单顺序追加到
Runtime/native 固定链接输入后。每项必须为绝对路径，经现有保护检查与共享预算的原生库、
链接脚本/TAPI 内容绑定后写入 `runtime_link_inputs.http_inputs`，参与缓存键和发布前复核。
非 HTTP 模块不读取该字段中的路径，也不新增身份键或参数。Windows 保留 `/NODEFAULTLIB`，
显式绑定 oldnames/iphlpapi；macOS prepare 仅在 SDK 文件存在时登记 libresolv.tbd，沿用 TAPI
对系统 dylib 内容未散列的既有信任边界，不恢复按名链接。

测试：`cargo test -p xiao-codegen-llvm --lib obfuscation`。上游报告没有实际变换计数时
必须返回 OBF-008，不能用 Changed、指令增长或摘要差异替代覆盖证明。

`process.rs` 承载 2026-12-15 书面批准的候选限制（128×/64 MiB/300 s/1 GiB）；历史 50× 已被本次增量替代，
Windows Job 与 Linux 进程组负责超限终止/收割；macOS 未验证而拒绝。预算不是发布阈值。
插件在预算不足且函数无任何可变换候选时也会置位 `budget_limited`；`changed_report` 仅接受严格同时为
`status=ran`、`eligible=false`、`eligible_sites=0`、`transformations=0`、`observation_reason=no_eligible_sites`、
`budget_limited=true` 的零候选记录，并且不计入 changed/transformations。任何有候选、有变换、其它原因或非 `ran`
组合仍按 `X11-CLI-OBF-007` 失败关闭；`budget_limited` 非布尔按 `X11-CLI-OBF-008`/inconsistent-transformation-record
拒绝；完全缺失该键时走既有 `ran` 分支（按未限流处理；冻结观测插件始终输出布尔字段）；其余必填字段缺失/类型不符
或不一致仍失败关闭，不构成限流放宽。零可变换候选本身不构成预算限流。
flattening 的结构性跳过仅接受冻结的 `skip_reason` `too few blocks` 或 `too many blocks`（仍不计入 changed/transformations；
其它 pass 或其它跳过原因继续 `X11-CLI-OBF-008`/unsupported-skip 失败关闭）。

边界：不提供任意插件路径、任意 pass pipeline 或动态降级；统计补丁独立审阅及发布签收仍待完成。

独立复审整改：`inputs.rs` 解析唯一实际库路径、绑定SDK/CRT搜索库存并验证受保护祖先；
R3在发布责任人书面接受的受信本地假设下继续检查保护证明，平台证明缺失/可写作为尽力防御
记录而非无条件拒绝；固定摘要、前后复核、缺路径拒绝不变。不适用远程/多租户/不可信构建。
辅助IR请求在工具启动前拒绝；旧三平台成功证据不等于此安全收紧后的可用性验收。

23C-R8 身份边界：SDK/CRT 搜索目录最多 64 个。库存共享 20,000 个条目（含文件、目录和别名）、
16 层目录深度（根为 0）和 2 GiB 实际读取量。普通文件数由同一条目上界约束，SHA-256 按 64 KiB 块流式计算。
直接链接输入与脚本引用共享 4,096 个展开节点、最多 32 层（首节点计入）、512 MiB 读取量和
65,536 次路径查找探测。重复引用逐次计费，仍按原顺序写入身份。脚本文本和 TBD 保持 1 MiB，
GNU 脚本保持每份 16,384 个令牌、4,096 个引用的上界。

库存不递归进入目录符号链接，文件别名按原名绑定规范路径的内容。脚本引用及按名选出的库必须解析到
显式搜索根内。显式 Runtime/HTTP 和其他原生文件可来自独立目录，别名须留在其所属目录或搜索根内。
macOS 系统 SDK 的 `usr/lib` 内文件符号链接可指向同一 `.sdk` 根（如 `System/Library/Frameworks`），
库存枚举仅对该 `.sdk` 根内由搜索根符号链接实际指向的目标按所属搜索根分别登记别名，库/脚本按名解析
只接受该搜索根自身登记的别名；未登记 `.sdk` 其他路径、显式直接输入或跨 SDK 目标不会因此获准。
非 macOS 保留既有规则：别名目标位于任一已配置搜索根内仍允许（固定 WSL 清单的跨根别名不受影响）。
固定 WSL GCC 的
`liblto_plugin.so` 仅保留其对应 `/usr/libexec/gcc/x86_64-linux-gnu/15/liblto_plugin.so`
的库存散列，仍受同一字节预算。该精确配对不增加链接搜索目录或脚本准入路径。

目录枚举、查找、读取、散列、脚本文本解析及归档成员检查使用同一构建 deadline。资源拒绝沿用
`X11-CLI-OBF-007` 的身份预算阶段，脚本深度/环及路径准入按 `X11-CLI-OBF-003` 报告。
规范路径逃逸为 `link-input-outside-manifest-roots`，TBD 保留 `tapi-outside-manifest-roots`。
检查在发布和提交成功缓存之前完成。截止检查是协作式的，阻塞的系统调用可能跨过截止时间；
规范路径检查依赖受信本地文件系统，打开及实际链接仍有 TOCTOU 窗口。原生验证仍保留单文件 `Vec`，
这些身份边界不构成对编译器进程真实 RSS 的硬上界。
[本次验证记录](../../../../../../docs/DevDocs/assets/23c/entry-20261215/r8-bounds/README.md)

23C-4A（2026-12-15）书面增量：星崽“接受128膨胀”，固定候选本地受信编译测试的 IR 增长现为128×；50×为历史临时候选。64MiB/300s/单编译器RSS1GiB不变，无pass/O自动例外。批准见 docs/DevDocs/assets/23c/entry-20261215/perf/threshold-approval.json（仓库相对路径）；原提案SHA与历史数据不改，macOS/对抗语料/独立复审pending仍阻止发布与最终签收。
