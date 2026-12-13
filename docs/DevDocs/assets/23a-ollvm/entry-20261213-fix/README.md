# 23A-FIX 回执：23B 继续阻断

2026-12-13。仅新增本目录探针、补丁和证据；产品 CLI/Runtime/ABI/registry 未改，无 commit/push，第三方源码/SDK/对象/EXE 在仓库外。

| 平台 | 有效 LLVM23.1.7 证据 | 结论 |
| --- | --- | --- |
| Windows x64 | MSYS2 UCRT64 插件头/ON 配置，GCC 构建 DLL、GNU opt 加载，再 MSVC clang 后端和真实 Runtime 链接；真实 Xiao 3样本 × 8集合 × O0–3 =96行，每行5次运行 | 96/96 stdout/stderr/exit 与各 O 级基线一致；84/84 固定种子重复 IR 一致。解决隔离工具的 Windows 加载问题，非 MSVC SDK 动态插件支持 |
| WSL Ubuntu26.04 x64 | 官方23.1.7发行包及 SHA256，匹配 SDK、RTTI=OFF 构建/加载；独立最小 IR ×8集合×4级 =32行，每行5次运行 | 32/32运行差分一致；仅独立样本，未运行 Linux 真实 Xiao Runtime |
| macOS ARM64 | 固定 Homebrew formula/bottle/源码身份方案及 ci-probe.sh | 无主机、无 CI 执行；阻断 |

Windows 真实输入 `control.xiao` 来自返回/循环教程语法组合，基线 stdout 原始字节 `0\n0\n1\n1\n`、stderr空、退出0。`error.xiao` 除零：stdout空、stderr含 `X06-RUNTIME-013`、退出3。`denied.xiao` 在 capabilities=0 时调用 print：stdout空、stderr含 `X06-RUNTIME-026`、退出3，未输出 must-not-print。所有组合逐字节比较，不用 verifier 代替运行。环境读取负例初试遭现有产物组件校验拒绝，原始响应保留 real-generation.json；后改用 stdout 能力负例，无产品修复。缺宿主事件插桩，不能扩称已验证所有能力检查顺序或零宿主调用。

调用链采用 verify → opt默认优化 → 混淆+verify → clang禁用IR优化仅后端对象 → 对象链接。全部非空组合覆盖，固定种子1，顺序sub→bcf→fla。最终对象摘要均有差异，但不能推出每个 pass 的真实效果：真实 Xiao 算术走 Runtime 调用，SUB 行普通整数算术计数为0，变换出现 volatile 噪声；缺逐 pass 最终机器码有效性签收。额外普通优化后的计数记录在 matrix.json，不能承诺普通优化不会削弱混淆。故有效性门槛仍阻断，不以 IR字节增长过关。

缺插件失败注入在两个有效平台均非零、零新IR，后端/链接未调用。该证据仅涵盖探针；产品原子发布、旧EXE处置、错ABI/崩溃/非法IR/预算跳过/零变换拒绝机制未实现。本批没有让失败行退回无混淆构建。

Windows 初试缺 bcrypt/advapi32 链接参数，windows-link-incomplete 保留失败日志；有效重跑补齐当前工具链已有系统库。Linux apt渠道给23.1.8~，初次SDK误配及RTTI不匹配的失败均保留，排除成功统计。最终 Linux 仅官方包、绝对SDK路径、`-fno-rtti`，插件不依赖 apt libLLVM。未将 LLVM21 证据混入。

推荐路线：先用 MSYS2 GNU opt+插件作为 Windows 隔离工具验证路线；如要求纯 MSVC，构建固定源码静态扩展专用 opt。Linux 使用匹配发行SDK插件，macOS运行已准备的CI后再裁定。插件/工具摘要、补丁、参数、种子和Runtime闭包进入未来缓存身份，详见 [冻结候选](freeze-proposal.md)、[三平台复跑](platforms.md)。`XIAO_OPT` 仅候选，未修改产品配置或CLI。

## 回执导航与未覆盖

- windows/、linux/：tools.json、matrix.json、commands.json.gz（原始stdout/stderr为hex，gzip无损）、fail-closed.json。summary.json汇总结构和5进程运行耗时；构建单次耗时仅命令记录，未完成5进程独立编译/RSS性能基线。
- windows-configure.log/windows-build-patched.log、linux-build-final.log：有效构建；其余 invalid/mismatch/incomplete 明确是失败尝试。
- source-identity.json、source-files.json、provenance-history.json、xollvm-cmake.patch、[许可审阅](licenses.md)：282文件摘要，265文件无匹配声明，来源闭包未签收；GPL/不明候选拒绝，未入产品。
- generate.py调用现有长度帧核心协议生成真实IR；matrix.py可复跑；build-linux.sh固定Linux SDK配置；ci-probe.sh准备macOS/Linux CI。日志路径为本机绝对路径，重跑必须另建回执目录以免覆盖原证据。
- 未覆盖：Linux/macOS真实Xiao差分，macOS构建加载；HTTP/TLS/取消/drain/close、panic/abort、资源归零、宿主副作用与完整错误优先级；不同种子、最终二进制复现、缓存失配、签名/供应链独立主审、来源闭包和B8入口重新签收。VM路径未改；未重跑VM回归，不能写成VM测试通过。

**裁定：Windows LLVM23插件工具路线和真实Xiao有限语义已取得新证据，Linux精确23.1.7插件加载及最小运行通过；仍不满足三平台、最终混淆有效性和许可退出条件，不进入23B。**
