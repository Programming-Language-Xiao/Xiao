# 23A 回执：阻断进入 23B

2026-12-13。本目录为可行性/许可/构建与调用点冻结候选，未完成三平台签收。产品代码、CLI、Runtime、ABI、registry 未修改；无 commit/push。

推荐路线：固定 xollvm 源码，先立 23A-FIX 验证 LLVM23.1.7 专用静态 opt 在 Windows MSVC/Linux/macOS 的构建与真实 Xiao 差分，再决定 23B。现有 Windows SDK 禁用插件；没有可以直接投产品的已验证三平台插件。

| 平台 | 实际证据 | 裁定 |
|---|---|---|
| Windows MSVC x64 LLVM23.1.7 | 配置成功但跳过插件，无 DLL；opt/llc 加载缺失插件非零、零新输出；最小 IR O0～3 校验及历史 Xiao IR llvm-as 校验成功 | 插件构建/有效加载未通过，未运行混淆产物 |
| WSL Ubuntu26.04.1 LLVM21.1.8 | 安装匹配 llvm-21-dev 后原样源码编出 Obfuscator.so；opt 加载及三 pass 单独/组合通过；20 次最小 IR 运行 stdout/stderr/exit 相等 | 仅 Linux21 有限通过，不证明23兼容 |
| macOS ARM64 | 上游方案/本仓库 CI 获取方式已检查；无本机、无 CI run | 未执行，阻断 |

候选：[candidates.md](candidates.md)。设计：[freeze-proposal.md](freeze-proposal.md)。复跑：[reproduce.md](reproduce.md)。原始 Linux 命令/退出/输出/耗时：[linux-probes.json](linux-probes.json)。Windows 身份：[identity-windows.json](identity-windows.json)。许可原文在 licenses/，上游构建脚本与 API 快照在 upstream/。

## 语义与有效性

`sample.ll` 是独立 LLVM 可执行探针，含整数、分支和 puts；不是 Xiao Runtime 能力替身。基线/fla/bcf/sub/all × O0～3，共20次输出精确 `23A OK\n`，stderr 为空，退出0。四配置固定种子1重复 IR 字节一致。脚本记录的是混淆后再 clang -O 的路径，因此既展示语义，也暴露再次优化可能抵消变换；冻结提议改为优化先于混淆、后端直接生成对象。

| 配置 | 文本 IR 字节 | switch 数 | 说明 |
|---|---:|---:|---|
| 输入 | 481（磁盘含CRLF；规范LF459） | 0 | 1条条件 br |
| FLA | 14302 | 2 | 发现 dispatcher |
| BCF | 15373 | 0 | 分支增长 |
| SUB | 3392 | 0 | 算术表达式增长 |
| 全部 | 62624 | 3 | 明显增长，不能视作安全保证 |

linux-statistics.json 的 branches 使用 `\bbr ` 口径，简单文本计数因字符串/符号命名可能不同；它是描述性 IR 统计，未作最终机器码有效性签收。ELF O0/O3 基线15992字节，FLA/all16160字节，BCF/SUB15992字节（linux-identity-size.log）；不能因大小相同断言未变换，也不能因 IR 增长断言最终对象保留所有混淆。单次运行/编译耗时已保存，不是五进程统计基线，RSS未测。

历史真实 Xiao IR `assets/20o-b3/entry-20261127-b3-4/logs/1b/llvm/control-26-o0.ll` 在 Windows llvm-as23通过；Linux组合变换及 obf-verify通过，变换输出 xiao-control-transformed.ll 和 xiao-ir-verify.log 已保存。未链接其历史Runtime，因此只证明该 IR 可变换/验证，不证明程序语义不变。日志还暴露上游 flattening 的详细内部输出，产品必须复审诊断控制。

Linux llc21 不识别 -load-pass-plugin，选择 opt。Windows llc23 识别该参数但缺DLL加载失败；不能据此推断 IR pass 会在 llc 正确执行。缺失插件均失败且零新输出；Xiao 产品自身的事务发布与旧exe处置尚未实现/验证。

## 未覆盖与阻断

- Windows有效 pass、LLVM23 Linux、macOS全部构建/加载/运行；SDK/插件签名、CRT与 ABI 同构建验证。
- 真实 Xiao 混淆前后 stdout/exit/错误码/错误优先级/能力负例比较；不得用独立样本冒充通过。
- 浮点/字符串/数组/字典/异常、HTTP/TLS教程、取消/drain/close、panic/abort和资源归零。
- 完整三平台矩阵、不同种子、最终二进制可复现、缓存身份变化、真实插件崩溃/错ABI/非法IR失败注入。
- 独立许可/逐文件来源/传递依赖/公告/供应链主审、具名发布责任人；B8入口条件重新核验。
- eshard源码获取失败未编译；Pluto未知许可默认拒绝；YANSOllvm GPLv3默认拒绝。

因此本批交付的是有原始证据的阻断回执和冻结候选，不是23A全部退出条件通过。23B保持关闭。所有门槛见 freeze-proposal.md。
