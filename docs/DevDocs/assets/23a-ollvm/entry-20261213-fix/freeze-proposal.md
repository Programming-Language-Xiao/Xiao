# 23A-FIX 冻结候选（不修改产品接口）

## 调用链与优化

当前 `toolchain.rs::compile_inner` 先验证 IR，再 `clang -target … -O<n> input.ll -o exe`；没有直接调用 llc。未来混淆分支须拆开：IR verifier → `opt default<O0..3>` → 固定 pass 顺序混淆 + verifier → `clang -O<n> -Xclang -disable-llvm-passes -c` 或匹配 llc 后端 → 仅对象链接。禁止 LTO、禁止混淆后再次默认 IR 优化。后端仍会折叠指令，任何“不会折叠”承诺须以 pass 专属机器码指标签收，IR 增长/对象摘要不同均不够。

`matrix.py` 对全部 7 个非空集合和空基线逐 O 级运行，后端禁用 LLVM IR pass，额外执行一次默认优化作为负面对照；保存 optimized/obfuscated/postopt 结构计数及对象反汇编。大型 IR/对象/EXE 留在外部工作目录。普通优化可能先将函数常量折叠，导致请求的 pass 零生效；不应把仅加载成功或 ModuleID 不同算生效。

## CLI、种子与缓存身份

未来原生 `-fla/-bcf/-sub` 映射 `flattening(minBlocks=2)`、`bcf(prob=100,loop=1)`、`substitution(loop=1)`；这些是探针参数，不是发布默认值。集合去重后固定 sub → bcf → fla；入口 `-passes=obfuscation,verify`，显式 `-obf-all`、`-obf-deterministic`、`-obf-verify`。其余 pass 不启用。所有开关默认关。VM/.xar/.xiaoc 请求混淆确定拒绝，不进入 VM 执行路径，不新增能力位。

探针公开固定种子 1；未来显式 uint64 十进制种子，0 的上游特殊语义拒绝或另行规范。输入来源/模块稳定身份参与随机派生，普通日志不回显种子。重复 IR 需规范 ModuleID 等路径字段后比较；不同输出文件名不构成不同随机输入。最终二进制的时间戳、UUID、build-id 另审，不能从 IR 重复一致推出二进制可复现。

新增 `XIAO_OPT` 只是接口候选，当前产品不识别；必须与目标宿主及插件 C++ ABI 完整匹配。Windows GNU opt 可处理 MSVC 目标 IR，但 GNU 插件不可加载进 MSVC opt。工具身份至少含 opt/clang/llvm-as、动态插件、SDK 包及关键 DLL 的 SHA256、源码 commit/tree、逐文件 manifest、补丁 SHA256、CMake 配置/编译器/CRT/EH/RTTI、目标架构；不能只比版本首行。

源码/依赖/Runtime 摘要、种子、pass 集合/顺序/参数版本、O 级、目标、全部工具身份、链接参数闭包进入原生缓存键；旧产物标“无混淆”。变化强制重建，禁用产品当前未经扩展的缓存直接复用。

## 失败关闭

所有阶段在独立 staging 目录；核验版本、插件摘要、注册、逐 pass 生效、退出状态和 verifier。加载失败/崩溃/非法 IR/缺工具/错 ABI/预算跳过/未覆盖必需函数立即停止，不重试无混淆路径。只有全部验证通过才原子发布新二进制及身份。失败不得用旧 EXE 充当本次产物。探针只保证自身失败行不调用后续阶段；产品事务发布尚未实现，不能宣称产品失败关闭已通过。

## 性能与退出门槛

每配置有 5 次独立进程运行，命令耗时及 EXE/对象大小落盘；缓存热、样本小，不能作为代表性性能签收。5 次独立编译中位数、峰值 RSS、真实负载吞吐尚缺。初始复审触发建议：体积/构建时间 >3×、运行 >2×，仅为候选，未冻结发布阈值。

23B 仍需三平台精确 23.1.7 构建/加载/运行、pass 专属最终机器码保留判定、产品失败关闭设计主审、许可证逐文件来源签收、HTTP/TLS/取消/关闭/资源生命周期回归。任何缺口保留阻断，不以 LLVM21、verifier 或独立 puts 样本替代。
