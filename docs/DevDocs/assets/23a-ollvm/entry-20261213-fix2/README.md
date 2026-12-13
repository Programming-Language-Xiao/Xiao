# 23A-FIX2：三平台有限技术矩阵通过，23B待来源与冻结签收

2026-12-13 后续设计：[23B-0 工具链与 CLI 冻结](../../../23b-ollvm-freeze.md)。[星崽书面来源风险接受](source-risk-acceptance.json)允许固定源码的 23B 候选推进，不等于来源已证或发布授权；以下来源阻断描述保留为当时审计结论，后续授权边界以书面接受及 23B-0 待决清单为准。本批仍不改产品。

## 第三方与来源披露（23 回执增补）

固定 xollvm 的 **282 文件中有 236 个来源不可证**。星崽于 **2026-12-13 书面接受风险，仅限 23B**，见[接受原记录及披露引用](source-risk-acceptance.json)；这不是来源已证明，也不是发布授权。鸣谢 **xollvm 作者与贡献者**；贡献者可通过 [Xiao Issues](https://github.com/Programming-Language-Xiao/Xiao/issues) 联系我们，提供来源、署名或授权线索。鸣谢不证明逐文件来源/授权。

23B-0 中枢决定已回填冻结：批准 Windows MSYS2 UCRT LLVM 23.1.7 GNU opt/匹配插件隔离于 MSVC clang 后端，Linux/macOS 同固定身份；诊断 `X11-CLI-OBF-001` 至 `010` 查重无既有占用；批准 seed 0/非原生/零生效拒绝与 EXE 唯一原子发布物（元数据内嵌）。性能阈值留 23C 基线后书面批准，具名审阅者仍待指定且阻止发布签收；等待中枢另开 23B-1，不在本批写产品。

### 下次 root README 更新清单

- [x] 已在[根 README](../../../../../README.md)加入“282/236、2026-12-13 星崽书面接受仅限 23B、不是来源已证明/发布授权”的披露、xollvm 作者与贡献者鸣谢及 [Issues 联系方式](https://github.com/Programming-Language-Xiao/Xiao/issues)；后续 README 更新须保留。

最新扩展追源：完成LLVM14.0.6/17.0.6全源包扫描、xollvm非shallow全部175可达commit树检索，并检查同作者und3ath/ollvm固定commit。46文件具体内容对应闭合、236仍缺精确对应，其中20有fork改写候选及补丁；原始作者/授权独立证明与发布签收仍0/282。完整逐项状态/命中commit/tag/失败来源见[source/audit-llvm23/extended/REPORT.md](source/audit-llvm23/extended/REPORT.md)。下段1/281是上一轮仅LLVM23基准的结果，不能与同作者fork内容对应混为授权闭合。

来源审计增量：已取得并完整校验LLVM23.1.7官方源码包，扫描180651文件，与固定xollvm282文件逐项比较。内容映射闭合1（仅LICENSE与官方许可文本相同）、未决281；发布来源签收0/282。逐文件原始/当前摘要、源路径候选、许可头与继承缺口、108份仓库历史改写patch及中文报告见[source/audit-llvm23/REPORT.md](source/audit-llvm23/REPORT.md)。Git作者记录/无官方匹配不证明自有，保持23B关闭。

2026-12-13。同一工作树继续，仅新增本目录和独立 `.github/workflows/ollvm-probe.yml`；不修改产品CLI/Runtime/ABI/registry，不commit/push。SDK、第三方源码、Rust归档、IR、对象与EXE留在外部/root、D:/Temp目录。

历史失败保留：首次dispatch因runner上下文遭422，随后run49101437958因Bash3.2空数组在Prepare失败；两项修复后，run49102044904成功，结果已本地校验回填，不覆盖旧失败证据。

## 已完成与待回填

| 证据 | 状态 |
| --- | --- |
| Linux真实Xiao 控制流/能力拒绝/除零 ×8集合×O0–O3 | 96/96运行差分通过，每行5个独立进程；84/84固定种子重复IR一致 |
| Linux独立最小IR | 32/32运行差分通过 |
| Linux低Runtime算术/控制流有效性 | 32/32运行差分通过；28个非空配置后端指令流不同，额外普通优化后28个仍不同且语义一致 |
| Linux HTTP/close 扩展 | 32/32差分通过，每行5次运行，161次本地GET；显式response/client close路径执行 |
| Windows23 | FIX真实控制流/能力拒绝/除零96/96，每行5次；GNU opt插件→MSVC后端，非MSVC SDK动态插件；HTTP/TLS/取消/关闭未覆盖，未复测FIX2低Runtime有效性样本 |
| macOS ARM64 | run49102044904 attempt1成功；真实96/96、最小32/32、effect32/32，failures=[]；HTTP/TLS/取消/关闭未跑 |
| 来源签收 | 固定commit/tree、282文件Git blob SHA256、根许可证和补丁已归档；逐文件导入来源未获证明，拒绝产品引入 |

Linux由当前未修改核心协议生成host IR，release Runtime同工作树构建。控制流stdout `0\n0\n1\n1\n`、stderr空、退出0；能力拒绝stdout空、stderr含`X06-RUNTIME-026`、退出3；除零stdout空、stderr含`X06-RUNTIME-013`、退出3。每行stdout/stderr/exit与同O级基线逐字节一致，错误码包含在原始stderr比较中。未用verifier替代运行。

HTTP由现有b8-runtime-archives.py制作同构建配套归档，回环对端HTTP/1.1，实际源码try/finally调用response_close/client_close；stdout `200\n2\nclosed\n`、stderr空、退出0。32行全部差分一致，28个混淆重复IR一致，161次GET均为/hello。未访问公网；TLS、取消和资源归零没有借此宣称通过。

macOS结果：[run49102044904](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49102044904)，head `bf493771c0c35ea03aa52b37529da60f0014ea8d`，branch codex/23a-ollvm-probe，artifact `ollvm23-macos-arm64-49102044904-1`。中枢报告job success；本机独立核验artifact manifest全部文件大小/SHA256、160行原始矩阵、84个真实重复IR、28个effect后端/后优化差异与语义一致，三套缺插件exit=1、无新IR/无后端/无发布。原始manifest SHA256 `5df58b7bc9b9d17168582e9031694a9652ea19b6237c3e68b55ec21776aff952`；未提供数字artifact ID和原ZIP摘要，不虚构。记录见macos-validation.json与macos/原始证据。

身份：macOS15.8.3 ARM64、runner image20261207.0585.1、Xcode16.4/16F6；Homebrew LLVM23.1.7_1，opt SHA256 `4457cf2c70a8dfacb58138ef788b84d030c410e5965ee0829763c50cd23cc9b3`，插件 `4647592d7d62b4adb799d99667f334c1b63dfd5cbc14f68d0fa063899332c7b1`。xollvm固定commit/tree与本地282文件Git blob清单一致，干净检出后应用归档补丁。clang/llvm-as/llc/SDK配置及Rust核心/Runtime摘要、动态依赖详见macos/host-identity.json、macos/real/xiao-identity.json；Rust自身LLVM22.1.2不作为插件23证据。macOS没有HTTP/TLS/取消/关闭运行证据。

verify→普通优化→固定sub→bcf→fla混淆+verify→clang禁IR优化仅后端→对象链接。所有7个非空集合、4个O级、种子1；缺插件注入均非零、无新IR、该行不调用后端/链接。finalize.py核对三套完整矩阵及重复IR才返回成功；产品发布事务和旧产物处置仍未实现。

普通优化会削弱混淆：O3 FLA switch数可降为0，BCF/SUB算术减少。固定effect样本仍保留最终指令流差异，只证明未全部折叠，不证明每个替换/所有函数保留或抗破解。详见 [effectiveness.md](effectiveness.md)。printf实际输出混合计算结果，不能只比较退出0。

## 复跑及失败记录

WSL运行 `bash .../entry-20261213-fix2/run-linux.sh`；绝对路径在脚本中固定，复跑需新回执/工作目录防覆盖。先`cargo build --locked -p xiao-driver --bin xiao-core`和`cargo build --locked --release -p xiao-runtime --lib`，目标目录/root/23fix2-target。Linux SDK、插件沿用FIX精确23.1.7且RTTI=OFF的有效重建，摘要及ldd见linux/host-identity.json。不能用apt23.1.8快照替代。

首次rustc PATH缺失，保留linux-path-failure/；debug Runtime令现有组件验证观察到未登记concurrency，保留linux-debug-runtime-failure/；改release Runtime后通过，没有绕过校验。HTTP对端首次默认HTTP/1.0被HTTP_UNSUPPORTED正确拒绝，保留http-peer-http10-failure/；对端改HTTP/1.1后重跑。主编排执行期间修改脚本曾令后续shell读取报EOF，必需的真实矩阵已完整结束，最小/有效性随后独立完成并由同一finalize门禁核验；最终脚本bash -n通过。失败尝试不计成功证据。

原始commands以gzip无损保存，stdout/stderr为hex；矩阵保存耗时、体积、IR结构与产物摘要。反汇编为小文本证据；大型构建产物未进仓库。最终回执SHA256清单覆盖小文件。5次运行是热环境小样本，不是5次独立冷编译/RSS性能基线。

## 未覆盖与23B裁定

三平台插件加载与有限真实语义技术矩阵已齐，macOS待跑阻断已解除；来源闭包独立签收仍未完成，**23B产品引入/实现暂不开放，可进入设计评审**。TLS受控证书、取消注入/close与取消竞争、drain、资源计数归零、panic/abort、完整错误优先级和零宿主副作用未形成FIX2混淆后证据；Linux HTTP成功/close源码finally执行不等于资源归零，不能外推Windows/macOS。VM路径未改，未重跑VM，不声明VM测试通过。

不同种子、最终二进制可复现、代表性性能/RSS、错ABI/非法IR/预算/零生效的完整拒绝矩阵、供应链/通知/签名闭包与B8入口主审仍需补齐。来源不明/GPL候选拒绝，根许可证不是逐文件来源证明。全部282文件（99实现、182构建/测试/文档、1许可文本）尚无独立来源签收，逐文件缺证与风险见source/unresolved-files.json和.txt；275无关键词命中，另7个命中也不自动清除。关键FLA/BCF/SUB、Utils/OpaqueUtils、AES/VM/ADec及注册器均需作者/导入来源、上游revision和通知保留证明。建议和必须实现前冻结项见[开闸建议](gate-recommendation.md)，不代发布责任人签收。

导航：[macOS CI及回填](macos-ci.md) · [候选](candidates.md) · [许可证与来源](licenses.md) · [冻结增量](freeze.md) · linux/summary.json、linux/effect/effectiveness.json、source/。
