# 23D-0 限域文档与最小示例回执

依据独立复审 restricted_23c_continuation_23d_documentation_only，仅准备已实测范围的文档/示例，同时继续23C补证，不进入23E签收/发布。不改产品、Runtime/ABI、registry、限额和根README，不commit/push；历史回执/复审结论原字节不动。

## 修改范围

- [build.md](../../../../UseDocs/tooling/cli/build.md)：将旧50×候选简述替换为独立混淆章节，核对实际parser/core的参数、非原生/辅助IR拒绝、001–010错误与phase、种子/缓存/可复现范围、128×限额、三平台实测/性能误差及未覆盖。保留普通build既有verified前提，明确混淆未verified，不升级状态。
- [obfuscation-example.md](../../../../UseDocs/tooling/cli/obfuscation-example.md)及同目录.xiao：两行单元素for、plain与O0三pass命令、输出1/LF/exit0，状态draft。不是新安装教程，不保证任意SDK可用，说明固定受信候选环境。
- CLI README与UseDocs README仅新增索引；不把例子接入自动verified/registry，不改其余语言/库文档。
- 23-ollvm-obfuscation-plan.md只增加本回执链接；独立复审R2/R3/R4/R5残项和C1关闭结论不改。

## 示例证据与门禁

本批不重新构建产品，复用同一源码的4A Windows/WSL实际CLI身份/运行与macOS run49457157655（HEAD59a7699e）56条新语料实测；SUB/BCF/FLA=1/31/1，stdout=31 0a（1/LF）、stderr空、exit0，重复hit且EXE摘要相同。macOS源码artifact与本例逐字相同。性能引用3B本地五次、macOS run49492151195五次，不把WSL当裸机Linux或跨机器排行。详细path/SHA和字节验证见doc-evidence.json。

命令/原始日志：bun run check:docs（含本地路径与Markdown锚点）、bun run check:usedocs、bun run check:layout；自定义check-doc-evidence.py验证源码字节、真实成功行/计数/cache、索引链接存在和根披露未变。外部GitHub链接为已有run/Issues引用，不请求网络也不声称本批重新核验远端；不运行全代码测试以充当文档验收。

## 披露与边界

根README的236/282来源不可证、星崽原限23B书面风险接受、xollvm作者/贡献者鸣谢、Issues联系方式全部保留；新页链接并重复说明，不将R3路径风险接受当来源/授权签收。128×后续批准限固定23B/23C受信候选编译测试，不扩展为通用来源证明/发布授权。

未完成23D-1：将新文档示例接入正式教程VM/原生门禁并冻结文档/源码/实测回执映射（混淆VM拒绝不变），完整文档交付与独立复审。23C继续TLS公开CLI crypto授权阻塞后的真实握手/证书失败、并发取消/close/drain内部归零、>64MiB真实边界、macOS1B/深CFG、EH载入、精确kill/断电等。23E来源/签名/具名技术和法务签收、registry/verified升级及发布仍未授权。本页不是阶段完整关闭声明。
