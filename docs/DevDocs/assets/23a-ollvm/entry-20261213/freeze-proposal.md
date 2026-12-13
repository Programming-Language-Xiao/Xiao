# 23A 冻结提案（待签收，不授权 23B）

日期：2026-12-13。只增加本目录探针资料；未修改产品、CLI、Runtime、ABI、registry，未 commit/push。

## 调用点核对

规划稿的“llc 直接编译”与当前源码不符。`xiao-driver/src/protocol/build.rs::build_toolchain` 将协议工具路径、版本、Runtime 和系统库注入 Toolchain；`native.rs::FrontendNativeDriver` 进入 NativeBuild。`xiao-codegen-llvm/src/toolchain.rs::compile_inner` 先 validate_llvm_ir，再运行 clang `-target … -O<n> input.ll -o output`，链接启动 shim、核心/HTTP 静态库。llc 存在于版本身份但本路径没有调用。不能把新增 opt 描述为现有 llc 之前的一行替换。

建议新增显式 `XIAO_OPT`（协议对应字段也须未来单独设计）。混淆路径：Xiao 已有安全优化/lowering → llvm-as 校验 → 匹配宿主的 opt 默认优化管线 → opt 混淆及 verify → llc 仅后端降级为对象 → 现有 clang 链接。最后一段避免 clang 再运行普通 IR 优化折叠 BCF/SUB；后端也可能折叠，必须检查最终对象。无混淆仍走原路径。Windows SDK 禁用插件时应使用固定源码静态注册 pass 的专用 opt；需要额外构建和工具身份，当前未证明。不得强设 LLVM_ENABLE_PLUGINS 绕过 SDK 限制，不把 Linux .so 复制到 Windows。

## CLI 映射候选

仅未来原生 build 接受 `-fla/-bcf/-sub`；集合去重、与输入顺序无关，固定执行顺序由版本化配置定义。xollvm 中分别对应 flattening、bcf、substitution，入口 `-passes=obfuscation`，必须提供显式 obf-all 配置（只载入插件或只调用入口可能零变换）。禁止启用其余 VM/字符串/反调试 pass。样本参数见 linux-probe.py，不构成全产品默认值。

O0～O3 均可作为设计输入，优化先于混淆；当前有限样本结果不足以冻结全部级别支持。任一开关用于 .xar/VM/.xiaoc、非法种子、未知配置均确定拒绝，错误码由 23B 另行登记，不能占用能力位。三个开关默认关闭；无匹配工具或实际零生效不得静默成功。函数跳过必须有可审计原因，安全门禁判断覆盖范围。

## 种子和身份

提议显式无符号 64 位十进制种子，默认固定为 1（非秘密；禁止常规日志回显），不采用上游 0 的特殊随机/模块 ID 语义。固定模块/函数稳定身份，移除临时路径对种子及 IR ModuleID 的影响。种子、开关集合、顺序/参数版本、插件源码 commit/tree SHA256、补丁摘要、二进制摘要、opt/LLVM SDK 构建身份、目标、O 级、Runtime 及链接闭包进入独立原生产物身份和缓存键；旧产物解释为无混淆，配置变化强制重建。现有工具版本首行和 FNV 指纹不足以单独证明插件来源。种子只进必要身份字段，不写普通诊断、报告或 seed manifest；探针固定值公开只供复跑。

同一进程并发不能共享可变随机全局状态；固定函数顺序与种子派生。重复 IR 相同只证明该输入的 IR 决定性，不能宣称最终 PE/ELF/Mach-O 字节可复现。链接时间戳、UUID/build-id、绝对路径、SDK、归档顺序另验证。

## 失败关闭

在独立暂存目录执行所有阶段；检查每个退出状态、插件存在/摘要、实际 pass 注册、IR verifier、变换计数。任何加载失败、崩溃、非法 IR、预算跳过导致未满足请求、缺工具或版本不一致均停止；不得重试无混淆路线。只在全部成功后发布新产物及其身份；失败时不得将已有旧 exe 误当本次成功产物。本探针仅验证 opt/llc 失败及零新输出，不证明尚未实现的 Xiao 产品失败关闭。

## 三平台 CI 方案（未执行）

现有 maintenance-regression 从 Windows MSYS2 ucrt64、Ubuntu apt clang/llvm、macOS brew llvm 获取工具；部分 B2/B6 macOS 工作流使用 llvm@21。滚动软件源和 GNU Windows 构建不能代替本批 MSVC LLVM 23.1.7 身份。

新增探针专用 CI 草案应采用 windows-2022 MSVC x64、Ubuntu x64、macos-15 ARM64 三个独立 job；固定 LLVM 23.1.7 源码包/commit及 SHA256、xollvm commit/tree/源码 SHA256，SDK 和宿主 opt 必须同构建。Windows 用静态 pass 扩展专用 opt；Linux/macOS 可试动态插件，但首选统一静态 opt 减少 ABI 面。禁止从 release/23.x 浮动分支构建。macOS 明确 uname=arm64、部署目标、SDK/Xcode、dylib 依赖及签名/隔离属性；若交付插件，完成签名与受控加载。只运行同仓库固定探针，不修改产品工作流；保存 run/job/attempt、工具摘要、源码许可、完整命令、产物摘要、失败日志。当前没有 run URL 或 macOS 执行证据。

## 必须补齐的矩阵与风险

三平台 O0/O1/O2/O3 × 空/fla/bcf/sub/全部（发布前再覆盖其余组合）× 固定种子重复/不同种子；整数/浮点/字符串/数组/字典/循环/分支/异常/panic/abort，真实 Xiao 错误优先级、能力缺位零宿主副作用、HTTP/TLS 教程、取消/drain/close、资源归零。比较原始 stdout/stderr/退出码、稳定错误码和宿主事件序列。插件缺失、错 ABI、崩溃、无效 IR、预算超限、种子非法、旧产物残留均需失败注入。

最终对象的基本块/条件分支/替换指令统计、体积、五次独立进程构建与运行耗时/RSS 必须记录。预算建议先作为复审触发器：体积或构建中位数超过基线 3 倍、运行中位数超过 2 倍需书面接受；尚无代表性基线，不冻结为发布阈值。

高风险阻断：Windows 现有 SDK 无动态插件构建；LLVM23 三平台未验证；真实 Xiao Runtime 语义矩阵缺证；第三方源码来源/许可证逐文件及公告审阅未完成；随机/UB/异常边界、优化折叠和 pass 静默跳过。独立供应链/许可/语义主审与发布责任人尚未登记。B8 独立审阅/B8-4C 入口条件本探针未重新签收。推荐先做 23A-FIX（专用静态 opt 的 LLVM23 三平台探针）；失败后按规划另立 Xiao IR/TAC 路线，不能直接开 23B 产品开关。
