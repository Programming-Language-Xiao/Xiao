# 23A-FIX2：23B仍阻断，等待macOS实跑与来源签收

2026-12-13。同一工作树继续，仅新增本目录和独立 `.github/workflows/ollvm-probe.yml`；不修改产品CLI/Runtime/ABI/registry，不commit/push。SDK、第三方源码、Rust归档、IR、对象与EXE留在外部/root、D:/Temp目录。

dispatch修复增量：中枢首次手动触发遭GitHub 422（路径env中的runner上下文不允许）。现改为首个shell step用RUNNER_TEMP写GITHUB_ENV；actionlint1.7.12复现旧版错误、修复版通过，环境变量传播实跑通过。详见macos-ci.md及dispatch-422-validation.json；远端需中枢推送后再试，macOS仍未执行。

## 已完成与待回填

| 证据 | 状态 |
| --- | --- |
| Linux真实Xiao 控制流/能力拒绝/除零 ×8集合×O0–O3 | 96/96运行差分通过，每行5个独立进程；84/84固定种子重复IR一致 |
| Linux独立最小IR | 32/32运行差分通过 |
| Linux低Runtime算术/控制流有效性 | 32/32运行差分通过；28个非空配置后端指令流不同，额外普通优化后28个仍不同且语义一致 |
| Linux HTTP/close 扩展 | 32/32差分通过，每行5次运行，161次本地GET；显式response/client close路径执行 |
| Windows23 | 沿用FIX有效证据，不在FIX2重写或冒充新运行 |
| macOS ARM64 | run49101437958在Prepare因Bash3.2空数组失败；标量兼容修复及本地YES/NO验证通过，待中枢重新dispatch，尚无语义通过 |
| 来源签收 | 固定commit/tree、282文件Git blob SHA256、根许可证和补丁已归档；逐文件导入来源未获证明，拒绝产品引入 |

Linux由当前未修改核心协议生成host IR，release Runtime同工作树构建。控制流stdout `0\n0\n1\n1\n`、stderr空、退出0；能力拒绝stdout空、stderr含`X06-RUNTIME-026`、退出3；除零stdout空、stderr含`X06-RUNTIME-013`、退出3。每行stdout/stderr/exit与同O级基线逐字节一致，错误码包含在原始stderr比较中。未用verifier替代运行。

HTTP由现有b8-runtime-archives.py制作同构建配套归档，回环对端HTTP/1.1，实际源码try/finally调用response_close/client_close；stdout `200\n2\nclosed\n`、stderr空、退出0。32行全部差分一致，28个混淆重复IR一致，161次GET均为/hello。未访问公网；TLS、取消和资源归零没有借此宣称通过。

verify→普通优化→固定sub→bcf→fla混淆+verify→clang禁IR优化仅后端→对象链接。所有7个非空集合、4个O级、种子1；缺插件注入均非零、无新IR、该行不调用后端/链接。finalize.py核对三套完整矩阵及重复IR才返回成功；产品发布事务和旧产物处置仍未实现。

普通优化会削弱混淆：O3 FLA switch数可降为0，BCF/SUB算术减少。固定effect样本仍保留最终指令流差异，只证明未全部折叠，不证明每个替换/所有函数保留或抗破解。详见 [effectiveness.md](effectiveness.md)。printf实际输出混合计算结果，不能只比较退出0。

## 复跑及失败记录

WSL运行 `bash .../entry-20261213-fix2/run-linux.sh`；绝对路径在脚本中固定，复跑需新回执/工作目录防覆盖。先`cargo build --locked -p xiao-driver --bin xiao-core`和`cargo build --locked --release -p xiao-runtime --lib`，目标目录/root/23fix2-target。Linux SDK、插件沿用FIX精确23.1.7且RTTI=OFF的有效重建，摘要及ldd见linux/host-identity.json。不能用apt23.1.8快照替代。

首次rustc PATH缺失，保留linux-path-failure/；debug Runtime令现有组件验证观察到未登记concurrency，保留linux-debug-runtime-failure/；改release Runtime后通过，没有绕过校验。HTTP对端首次默认HTTP/1.0被HTTP_UNSUPPORTED正确拒绝，保留http-peer-http10-failure/；对端改HTTP/1.1后重跑。主编排执行期间修改脚本曾令后续shell读取报EOF，必需的真实矩阵已完整结束，最小/有效性随后独立完成并由同一finalize门禁核验；最终脚本bash -n通过。失败尝试不计成功证据。

原始commands以gzip无损保存，stdout/stderr为hex；矩阵保存耗时、体积、IR结构与产物摘要。反汇编为小文本证据；大型构建产物未进仓库。最终回执SHA256清单覆盖小文件。5次运行是热环境小样本，不是5次独立冷编译/RSS性能基线。

## 未覆盖与23B裁定

macOS真实执行与run回填、来源闭包独立签收均未完成，**23B不开放**。TLS受控证书、取消注入/close与取消竞争、drain、资源计数归零、panic/abort、完整错误优先级和零宿主副作用未形成FIX2混淆后证据；HTTP成功/close源码finally执行不等于资源归零。VM路径未改，未重跑VM，不声明VM测试通过。

不同种子、最终二进制可复现、代表性性能/RSS、错ABI/非法IR/预算/零生效的完整拒绝矩阵、供应链/通知/签名闭包与B8入口主审仍需补齐。来源不明/GPL候选拒绝，根许可证不是逐文件来源证明。推荐先让中枢dispatch已备macOS工作流，再补来源主审；不要以技术有限通过绕过23B门槛。

导航：[macOS CI及回填](macos-ci.md) · [候选](candidates.md) · [许可证与来源](licenses.md) · [冻结增量](freeze.md) · linux/summary.json、linux/effect/effectiveness.json、source/。
