# macOS 23B 产品 CLI 实测证据

[run 49156803838](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49156803838)，attempt 1，分支 codex/23a-ollvm-probe，HEAD `044c464e662967584a353de8213a38ee9dcb8c38`。[product-arm64 job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49156803838/job/151216164069) 和原 macos-arm64 job 均 success；此目录只导入产品 job 证据，不将旧探针 job 混作产品验收。

[verdict](verdict.json)：**product_complete=true、real_opt_faults_complete=true、release_ready=false**，独立复审 pending。macOS 15.8.3 ARM64、Xcode 16.4/16F6；完整身份见 [run](run.json)、[host](host.json)、[observer manifest](compiled-macos-manifest.json)、[linker](linker-identity.json)、[固定运行 formula 闭包](fixed-runtime-formula-closure.json)、[依赖 roots](dependency-roots.json)及[动态库/摘要](dependencies.json)。统计插件 SHA256 为 `b58f90a9f656b247c638508c9f290708bb0877ba6645e1c6f89c22ccb640b3a5`；manifest SHA256 为 `06100c41bbf22695f84ef91685a4f0bc51eeda268616d14d6d0aa8a6dc81d821`，已与 host 记录匹配。source identity JSON 内容与本批固定记录一致（原文件行尾不同不冒称字节相同）。

[product.json](product.json)是实际 xiao build CLI 的逐行记录，包含命令案例、pass、O级、诊断及 stdout/stderr/exit hex、完整 EXE SHA256、内嵌身份读回和缓存状态。三样本（控制流、环境能力拒绝、除零）×O0–O3×七非空集合加普通基线，共96行：12普通基线成功、27混淆成功且逐字节语义一致、48零生效OBF-008、9预算OBF-007。拒绝均验证旧 EXE 完整、无新公开 IR 和新增成功缓存；未把拒绝算混淆成功。

另9项真实 CLI 检查：同 seed 不同输出名完整 EXE 相同且缓存 hit；seed 2、uint64最大值均语义一致、EXE不同且 miss；源码内容变化 miss、恢复 hit；缺插件OBF-002、坏插件摘要OBF-003、零生效OBF-008、预算OBF-007，均保持旧EXE。独立复核了摘要中的 seed/cache断言；坏插件是在产品身份预检拒绝，不声称错误ABI插件曾被产品接纳。

[real-opt-faults.json](real-opt-faults.json)为真实 opt/同SDK隔离故障插件的注册失败、abort崩溃、非法IR verifier拒绝和缺插件，退出分别1/-6/-6/1，原始stderr保留；无后端/发布、旧sentinel完整。此范围不等于产品接纳配套身份后故障插件的端到端矩阵。[资源测试日志](resource-tests.log)另记11通过、2个仅供子进程启动fixture ignored；不代替真实CLI证据。

导入：[import-receipt.json](import-receipt.json)记录 artifact ID `16694776107`、名称 `23b-macos-product-49156803838-1`、API digest `sha256:abd4f0b1cc80db024a3cf83dcc65bc52d3a430a26295ef4b83291f98a0cdda1f`、大小67046字节及本地逐文件验证。原[artifact-manifest](artifact-manifest.json)的29个文件均核验大小/SHA256；只选17个小证据文件导入，约107KB，无IR/对象/EXE/SDK。未提供本地原ZIP，API digest作为GitHub元数据记录，不冒称已独立复核ZIP摘要；原manifest中未导入文件保留来源条目，导入清单另列所选文件的摘要。

仍未完成：全物料逐项变化缓存矩阵、产品接纳配套身份后的端到端故障矩阵、具名独立复审/来源签收、签名分发及并发/中断/断电发布证明。临时候选预算不变，正式性能基线/阈值留23C；本次成功不是发布就绪。
