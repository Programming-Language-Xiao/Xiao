# 23B-1 协议与原生产物身份提案（待批准，尚未实现）

续批说明：本文件保存上一轮格式提案。当前工作区已有对应实现候选，用户要求保留并继续；实际状态以[续批回执](README.md)为准，标题中的“尚未实现”是原提案时点，不是当前代码状态。统计补丁与独立复审尚未完成，不据此宣称冻结实现验收完成。

本批用户已授权实现固定工具链、CLI、身份/缓存和失败关闭；不授权发布、commit/push，也不改变 Runtime/ABI/归档能力/registry。23B-0 第 3、4、7 节仍将下述具体格式列为中枢待批；本文件提供可审阅方案，不将提案写成冻结事实。

## 拟批准格式

1. CLI → 核心原生 build 请求增加可选 `obfuscation` 对象：

   ```json
   {"schema_version":1,"passes":["sub","bcf","fla"],"seed":"18446744073709551615"}
   ```

   缺省表示关闭；存在时 pass 非空、无未知项，核心再规范化为 sub→bcf→fla。seed 仅 ASCII 十进制字符串，范围 1..uint64 最大值；CLI 默认填 `"1"`，不得经过 JS Number。核心同样验证类型、范围、版本和原生入口，防止绕过 CLI。工具路径与受控清单引用属于已有工具链注入方向，后端不读取环境。

2. EXE 增加独立构建身份数据，使用独立标识 `xiao.obfuscation.v1`，不扩展冻结 Runtime 元数据结构、能力位或归档格式。记录规范配置、参数/管线版本、源码及补丁清单摘要、完整工具和依赖闭包摘要、Runtime/链接输入摘要、目标/O 级、输入/最终 IR 摘要及生效记录摘要。seed 在受控身份中仍用十进制字符串。内嵌身份必须在链接后、发布前读回验证。旧 EXE 无该标识即无混淆。

3. 缓存使用独立域 `xiao.obfuscation.v1`，对上述身份的规范编码计算 SHA256；路径不参加内容身份，按语义保留链接输入/补丁次序。缺失或不可读的身份直接拒绝，不能采用 `<unreadable>`。命中必须重新验证 EXE 摘要、内嵌身份与完整成功/生效记录。普通构建缓存不改域。

4. 公共 JSON 仅返回实际 pass 集合、参数/管线版本、构建身份摘要及发布结果；不输出 seed、绝对工具路径、完整清单、原始 argv 或第三方 stderr。失败沿用现有退出类别，使用已批准 X11-CLI-OBF-001..010。

## 已核对的实现接点

- `cli/ts/src/commands/parser.ts`：build 尚无混淆参数；help/version 在命令分派前处理，`--` 后应用参数已独立处理。
- `xiao-driver/src/protocol/{request,service,build}.rs` → `native.rs` → `xiao-codegen-llvm/src/{build,toolchain}.rs`：当前生成 IR 后直接 clang 编译/链接。混淆必须使用独立分支，避免默认关闭时发现 opt 或改变原有行为。
- `NativeBuild::link_module` 当前把请求输出交给编译器，校验失败会删除该输出。混淆分支必须先将整个构建重定向至目标同卷独占 staging，校验完成后才原子替换，不能复用请求目标作为工作文件。
- 固定源码已有 `ObfReport.h` 的逐函数/pass 报告及 `IRBudget.h`。`Changed` 来自 PreservedAnalyses，未提供每项实际变换计数；不能未经核验将其等同于冻结要求的计数和覆盖证明。
- `ObfuscationOptions.cpp` 上游默认 IR 倍数为 50、硬上限为 0。该默认值不是中枢已批准的预算；23B-0 明确不允许自行选择无限预算或宣称资源限制已支持。正式性能阈值仍留 23C。

## 证据与当前边界

读取了 23 总计划、23B-0、FIX2 README/freeze/来源风险接受/gate recommendation、FIX platforms、Windows tools 身份、FIX2 Linux/macOS host identity 及 CMake/实际工作补丁。Windows 固定源目录存在，git 状态仅 CMakeLists.txt 修改，与归档补丁的修改范围一致；未将该观察当作完整 282 文件摘要复核。

宿主可找到 bun/cargo/wsl，WSL 列出 Ubuntu-26.04；尚未运行产品测试或真实混淆构建。macOS 本批未执行，历史 macOS 探针不能算本批通过。代码目录诊断查重未发现既有 OBF-001..010 实现。没有修改产品、Runtime、ABI、registry、根 README 或教程 verified。

## 批准后实施与验收顺序

1. parser 和核心请求双重校验：七集合、排列/重复、O0..O3、seed 边界及非原生入口；确认错误不泄漏值。
2. 固定清单内容预检与隔离 opt：verify → default O → 固定 pass/seed/verify → 覆盖/预算检查；任何失败断言后端调用数为零。
3. 独立原生身份与缓存域；逐项改变工具/插件/清单/补丁/Runtime/目标/O/pass/seed 验证 miss。
4. 同卷 staging、发布前身份/产物校验、原子替换；每条失败注入预置旧 EXE 并比较摘要，无成功回执/缓存，辅助 IR 仅成功发布后写。
5. Windows/可用 WSL 控制流、能力拒绝、除零差分；相同/不同 seed；单独记录各平台的实测和未覆盖项，不宣称发布就绪。
