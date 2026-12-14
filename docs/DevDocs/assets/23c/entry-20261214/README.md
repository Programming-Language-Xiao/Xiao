# 23C-0 计划及R7/R8前置硬化回执

仅23分支实施，不合并main、不发布、不commit/push。23B沿用最终独立restricted_handoff_to_23c，full_23b_acceptance=false、release_authorized=false；不改独立复审原结论。分批范围及证据格式见[执行计划](../../../23c-ollvm-hardening-plan.md)。本批代码修改后macOS须重新dispatch，历史run49233884665/9dfe8a67不代表本修订通过。

## 实现与验证边界

R7：所有TBD（包括显式绝对路径）需canonical实际文件位于manifest link_directories根内；symlink逃逸拒绝。UTF8/无NUL/1MiB文本上限、精确schema行、数字且不重复的顶层tbd-version、targets含宿主macOS架构、/usr/lib或/System/Library下绝对.dylib install-name，关键字段缩进/重复/路径穿越及错目标拒绝。可支持折行targets数组。仅受控SDK结构子集，非完整YAML/TAPI解释；install-name系统dylib字节未哈希，受信本地/OS残余不变，不推广远程/多租户。

R8：原生校验改为接收同一有界读取的字节，不再按路径重复fs::read。库存仍64KiB流式哈希；文本最多1MiB，GNU词法借用原文并限16384 tokens/4096 references，不创建clean/spaced副本，父字节在递归前drop。共享节点/累计字节/深度及deadline不变，R10错误传播保留。原生单文件仍可能持有累计512MiB预算内Vec，未宣称完全流式原生归档验证；全物料重复引用还会按次读/计量。协作deadline不能中断阻塞syscall。原生格式结构验证不因改为单读而放宽，bitcode/薄归档/未知输入继续拒绝。

新增测试覆盖根内合法stub、空根/显式根外/Unix symlink逃逸、错targets/install/version/重复/缩进字段、文本超限、token上限、读取计量，以及隔离RSS夹具。已有循环/深度/小预算/LTO/脚本引用内容变化测试保留。R1辅助IR拒绝、R2内容身份/前后复核、R3受信本地、失败关闭/原子EXE发布及原候选限额均未修改。

## RSS实际测量与限制

[测量脚本](measure-windows-rss.py)通过Windows GetProcessMemoryInfo读取内核PeakWorkingSetSize，10ms轮询，三次独立测试进程；[原始数据](windows-rss.json)与三份windows-rss.N.log保留。夹具为24层各1MiB GNU文本，末端32MiB原生输入，真实调用生产bind逻辑。峰值包含fixture创建和Rust测试框架，不做扣除；不是整个CLI/编译器或进程树总峰值，不证明所有输入小于1GiB，未用于批准正式性能阈值。

本机Windows身份夹具实测，WSL/macOS RSS测量未执行，后续分别time-v/time-l及真实核心/子工具单列；不将Windows单平台测量写成三平台。23C-3需完整冷构建五次及语义/运行路径测量，正式阈值仍待星崽书面批准。

## 未完成与下一批

完整R4工具/SDK/CRT/Runtime/补丁逐项有效变化成功cache miss/hit、接纳身份后的产品故障插件、并发/中断/断电恢复仍缺；建议优先23C-1逐物料cache/fault矩阵，然后23C-2语义/有效SUB调查。三平台完整O级/pass/HTTP/TLS/取消/drain及资源归零、来源236/282缺证、签名/最终具名签收、正式性能阈值均不在本批完成。registry/教程verified/根README不改。macOS当前修订TBD准入和链接实际成功待新dispatch，不预写通过。

本批最终实跑：Windows全库93通过/3忽略，WSL94通过/5忽略（含RSS及原固定SDK复现的显式ignored）；Windows/WSL实际CLI quick各17行complete=true。三样本FLA差分、seed/cache/身份及R1/缺坏插件/零生效/预算保旧通过，不能升级全矩阵。原始摘要：[Windows](windows-quick.json)、[WSL](linux-quick.json)；原始全库日志：[Windows](windows-tests.log)、[WSL](linux-tests.log)。[验证汇总](validation.json)记录代码/核心/摘要SHA256及边界。RSS三次内核峰值39768064–39989248字节，仅Windows隔离fixture，非整个编译器。TS19测试/类型、fmt、相关clippy及公共API覆盖100%通过；本修订macOS仍未执行。
