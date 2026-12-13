# 23B-1-FIX2/3：observer 清单与 COFF/map

## FIX8：固定运行 formula 依赖闭包

run `49155245661` 在 libz3 动态库准入失败。本次取消 FIX7 的“仅 LLVM/lld 两根”边界，改为从 llvm/lld 开始，逐层 `brew info --json=v2 <formula>` 遍历声明运行依赖，并用受支持的 `brew deps <formula>` 交叉核验。不是按报错逐个加目录，不使用动态元数据自动放行。

固定 [运行闭包清单](macos-formula-closure.json)来自各 formula 的 Homebrew 官方 API，记录源码 SHA256、arm64_sequoia bottle SHA256、版本/revision 与依赖边：llvm 23.1.7_1、lld 23.1.7、z3 5.5.0、zstd 1.6.0、lz4 1.11.1、xz 5.8.5。运行时必须精确匹配固定节点、所有依赖边、安装 bottle 状态和解析后的 keg 版本；缺元数据、额外依赖、缺依赖、版本/摘要或路径漂移均失败，不能安装未核验库作为补救。范围是递归运行 formula 闭包，不宣称 build/test-only formula 或独立供应链审阅完成。

artifact 的 dependency-roots.json 记录闭包内每个实际 root 和其版本/revision/bottle/源码摘要；brew-dependency-formulae.json 保存逐层原始 JSON 和命令输出，brew-dependency-scope.json 区分运行与构建测试边界。observer manifest 新增固定闭包 JSON 的内容身份，并继续登记实际插件/linker/递归动态库 SHA256，构建结束与产品加载前仍复核摘要。动态扫描按实际 LC_RPATH 解析，符号链接解析后只接受固定闭包内的 root 或系统库，liblld* 仍须属于固定 lld keg；未知路径或无法解析继续失败。

本地语法、严格 LF 的固定 commit/补丁 check/apply、282 文件摘要及 materialization identity 不变，actionlint、docs/usedocs/layout/diff 检查通过。本机无 macOS，固定闭包的 runner 实际安装、动态解析与产品执行待中枢重新 dispatch，不声明真机通过。不改产品语义/Runtime/ABI/registry/根 README，不 commit/push。

## FIX7：按实际 LC_RPATH 核验独立 lld 库归属

run `49153866063` 插件链接成功，扫描 ld64.lld 依赖时错误把 `@rpath/liblldELF.23.1.dylib` 一律拼到 LLVM keg。已下载该 run artifact，linker-identity.json 记录实际 linker `/opt/homebrew/Cellar/lld/23.1.7/bin/ld64.lld`，解析到同 keg 的 `bin/lld`，SHA256 `28df90fbcadf4ab20db9e9dd2fd0ada63d5dce0dd92839774508ce6dbc8544bd`；这不是 LLVM SDK 内置 linker。该失败 artifact 未证明 liblldELF 实物位置，本次不虚构其 SHA256。

修复扫描：从当前 Mach-O 与入口可执行文件的 `otool -l` 读取 LC_RPATH，按记录顺序解析 @loader_path/@executable_path/@rpath；不再把所有 @rpath 映射到 sdk/lib，不以搜索安装任意库补缺。解析路径必须存在、符号链接解析后仍在固定 LLVM/lld keg 内；liblld* 更须属于已校验版本/revision/bottle 的 lld keg，否则停止。按本次明确边界，其他 Homebrew keg/外部动态库均拒绝，即使旧依赖版本快照列出该 formula 也不能获得目录放行；系统 `/usr/lib`、`/System/Library` 保持系统库边界。

artifact 新增 `dependency-roots.json`（两个固定 keg、版本/revision/bottle）、`lld-file-inventory.txt` 与 `lld-library-ownership.json`（brew list lld 实际声明的 liblld 路径、解析路径和 SHA256）。递归扫描的 dependencies.json 逐步记录 install name→实际路径→SHA256→LLVM/lld 归属，失败前已解析证据也保留。缺 liblldELF、错误版本、未知/缺失 rpath 或外部库均直接报告，不安装未验证库。最终 observer manifest 仍登记实际插件、linker 与全部准入依赖文件，并在写入产品清单前逐项复核摘要。

本地仅验证了解析逻辑（lld @loader_path/../lib 正确归属、缺库/外部路径拒绝），不是 macOS 真机库证据。Python 语法、严格 LF 源码/补丁及 unchanged materialization identity、actionlint、docs/usedocs/layout/diff 检查通过；真机 liblldELF 归属与执行结果待中枢重新 dispatch。本次不改产品语义/Runtime/ABI/registry/根 README，不 commit/push。

## FIX6：独立 Homebrew LLD formula

中枢报告 run `49152484579` 已成功重建统计插件，最后因 LLVM formula 的 bin 不再包含 ld64.lld 失败。本次在 Homebrew 安装列表增加 lld，从 `brew --prefix lld` 定位实际 `bin/ld64.lld`，不使用其他系统链接器或猜测 LLVM SDK 路径。

固定来源记录见 [macOS LLD 身份](macos-lld-source.json)，依据 [Homebrew 官方 formula API](https://formulae.brew.sh/api/formula/lld.json)（返回 generated_date 2026-12-10）：stable 23.1.7、revision 0、源码 SHA256 `dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c`，arm64_sequoia bottle SHA256 `e3583b85234f2f099ca2664ed32b45cecb90babd4de86d9512aced43b3ac0d91`。脚本严格比较 formula 与归档记录、安装来自 bottle、执行 ld64.lld --version 精确包含 23.1.7；版本/来源摘要漂移直接失败，不回退未验证 linker。元数据核验不声称本机已获得 macOS linker 实物摘要。

LLD formula 的声明依赖固定为 llvm/zstd，与 brew deps lld/llvm 输出合并后逐项比对归档安装版本；递归 otool 现在允许经过版本校验的 lld 安装根，并把实际链接器及动态依赖字节 SHA256 编入 observer manifest。链接器在插件构建前记录摘要，结束时全文件重查；artifact 保存 brew-lld.json、linker-identity.json（实际路径、resolved path、版本、SHA256 与固定来源）及依赖证据。产品原有 manifest linker → --ld-path 参数会自动使用此实际路径，无需改动产品逻辑或语义；缺文件/身份不符继续失败关闭。

本次本地 Python 语法、严格 LF 的固定 commit/两个补丁应用与 282 文件核验通过，materialization identity 与 FIX3 完全相同；actionlint、docs/usedocs/layout/diff 检查通过。实际 macOS 安装/执行仍待中枢重新 dispatch，不用元数据或本地 LF 验证冒充真机通过。不改产品/Runtime/ABI/registry/根 README，不 commit/push。

## FIX5：brew deps 参数兼容

中枢报告 run `49151072400` 安装 LLVM 已成功，但当前 brew 不支持 `deps --recursive`，脚本在插件构建前退出。本次改为 `brew deps llvm`，与 `brew info --json=v2 llvm` 的 dependencies 字段取并集；每个名称仍须在归档依赖版本快照中存在且安装版本精确匹配，不补装未知依赖、不因参数失败跳过校验。精确 LLVM 23.1.7/revision 1/源码包及 bottle 摘要、poured_from_bottle、observer 文件 SHA256 和固定补丁验证保持不变。

新增 artifact `brew-dependency-scope.json` 保存命令、原始输出、声明依赖及核验名称，明确 `recursive_formula_closure_verified=false`。该查询不作为完整传递 formula/构建依赖闭包证明；后续 otool 仍递归核验实际加载动态文件的允许目录及 SHA256，但不将动态链接闭包外推为完整源码/静态供应链闭包。发现未登记目录、缺失文件或版本漂移继续拒绝，不安装未验证依赖。

本地 Python 语法、等价 LF checkout 下的 282 blob 与 CMake→observation 严格 check/apply、actionlint、docs/usedocs/layout/diff 检查通过。最终 materialization identity 与 FIX3 相同，无需更改产品 manifest 或 Windows/Linux 证据。macOS 真实插件构建仍待中枢重新 dispatch；本次只改准备脚本和回执，不改产品/Runtime/ABI/registry/根 README，不 commit/push。

## FIX4：恢复已验证的 Homebrew 安装路径

中枢报告手工提取 LLVM bottle 后在 CMake clang 探测连续触发 dyld `_Z3_ast_to_string` 缺失，属于 libLLVM 与 Z3 动态依赖未按完整 Homebrew 安装/链接闭包配套；不是 CMake/observation 补丁应用失败。本次按用户明确授权恢复 23A 已成功的 `brew install llvm cmake ninja` 路径，不再手工下载/解包 GHCR bottle，不移动、替换或自建 Cellar/opt 链接，不跳过依赖或改签名检查。

安装后必须核对 llvm-config 精确 23.1.7、formula stable/revision=23.1.7/1、源码包 SHA256、arm64_sequoia bottle SHA256 与归档一致、poured_from_bottle；任何漂移直接失败，不接受“同主版本”。归档 brew info、已安装版本及递归依赖 formula；依赖集合和各依赖安装版本严格比对 23A 快照，otool 递归动态库必须来自该版本核验后的 Homebrew 闭包、固定 LLVM 或 OS，实际字节全部进入 observer manifest；构建前后继续逐文件 SHA256 复核，产品运行期校验未删。Homebrew 安装导致重定位的文件身份在受控安装完成后冻结，不能用旧 runner 文件差异绕过校验。

固定 commit、显式 LF checkout、CMake → observation 严格应用顺序及源码树摘要全部保持。FIX4 本地再次完成 282 blob 摘要核验与两个补丁 check/apply，materialization identity 与 [FIX3 LF 证据](fix3-lf-materialization.json)字节完全相同，无需更新源码或三平台 observer 模板。Python 语法、actionlint 及文档/diff 检查通过；本机没有 macOS，dyld/插件重建仍待中枢重新 dispatch，不将等价 LF 校验写成 macOS 成功。

以下 FIX3 手工 bottle 安装描述保留为失败历史，已被本 FIX4 安装路径替代。Windows/Linux 成功证据不变；本次仅修改 macOS 准备脚本与回执，不改产品/Runtime/ABI/registry/根 README，不 commit/push。

## run 49146022774：严格 LF 补丁准备修复

中枢报告该 run 在 CMake 补丁应用失败。旧 prepare-observer 强制 `git archive -c core.autocrlf=true`，令补丁输入成为 CRLF；其非仓库目录又隐含使用宿主 git apply 配置，macOS 与 Windows 的补丁上下文行为不同。现改为与 23A 成功路径一致的固定 fetch/checkout：目标独占 Git 仓库显式 `core.autocrlf=false`、`core.eol=lf`，fetch 固定 commit 后 detached checkout；先逐项核验 282 个 Git blob SHA256，再依次 `git apply --check`、`git apply` 归档 CMake 补丁及归档 observation 补丁。不再依赖 archive/autocrlf，不重新拼造观察代码，不使用 `--ignore-whitespace` 或其他宽松匹配。

Windows 本地 macOS 等价 LF 树和 WSL 原生 LF 树均实际通过严格应用，两边 [materialization identity](fix3-lf-materialization.json) 完全一致，LF 应用后内容树为 `33ee3d779686e2b990aa184ae548b53a61de541bc01e4f84777bfb0e627babeb`。两个归档补丁均原本 LF，应用副本摘要与归档摘要相同。应用补丁后，另一步显式恢复原已验证物化规则：六个观察文件保持 LF；其余文本按已归档物料恢复 CRLF，原字节已匹配的二进制不转码；每个最终文件长度与 SHA256 必须精确匹配现有 source-files.json，否则失败。该步骤发生在严格补丁应用之后，不掩盖上下文差异。

最终 282 文件清单、source-identity、补丁摘要、应用后物化树摘要均不变，因此 observer manifest 无需重生成，Windows/Linux 已通过的构建身份和结果保留。macOS prepare 同时显式设置 LF fetch/checkout，并归档 materialization-identity.json 到 artifact。macOS 真机执行仍待中枢重新 dispatch，本机验证不冒充 macOS 成功。本次仅修改两个准备脚本及回执，不改产品、Runtime/ABI/registry/根 README，不 commit/push。

## 失败归因与身份边界

[run 49143538600](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49143538600)，attempt 1、product-arm64、HEAD `456543dfb37427ac40e56aec425277d62edfe632`，prepare 在 `sdk-tool` 摘要处失败；下载的 prepare.log 确认发生于插件构建之前，sdk-tool 是 `llvm-config`。因此不能将这次失败仅归因为统计插件 SHA256；不接受 runner 上同版本不同字节，也不删校验后继续。

核对原工作区：Windows/Linux 已是统计补丁插件（Windows `b3ac7b56d0bbf2585c8098af675250283c8557e5e6637fe903eb53b19b90f3ea`，Linux `c48b517f4c225279d5f987ecfab9f8f4662159786a27213a140c8fcf346a8b5a`），含 CMake+observation 补丁及应用后树；macOS 仍是旧插件身份。修复前的三份清单完整保留于 `manifest-history/*-before-fix3.json`，只作为审计历史，不由产品读取。

现在三平台产品默认清单显式带 `manifest_variant=23b-observer-v1`、`parameters_version=1`、`build_state`。核心同时精确校验变体、参数版本、ready 状态、两个补丁摘要及顺序、282 文件清单 SHA256 和应用后树 SHA256；旧清单不能冒充 observer。身份及缓存包含该变体，参数仍固定 sub(loop=1)→bcf(prob=100,loop=1)→fla(minBlocks=2)、seed 十进制 uint64，资源策略不变。

## macOS 受控构建变体

没有 macOS 新统计插件实物摘要时不虚构“ready”清单。仓库 macOS observer 模板为 `requires-controlled-build`，无旧插件文件条目，直接编译该模板的产品混淆请求失败关闭。`prepare-macos-product.py` 必须：

1. 下载固定 LLVM 23.1.7_1 arm64_sequoia GHCR bottle，校验 `c93fada41d7af629c53e6db771d2f64e77ff1a8c9b1b19fdb59bab5003c329a8`；把 disposable runner 旧安装移到隔离工作目录留证据，再将精确 bottle 提取到其固定 install name，不接受旧 runner 的 relocated llvm-config。
2. 从该已验证 bottle 的文件生成逐项工具 SHA256，并在构建前归档；未按旧 23A 文件哈希忽略差异，而是使用固定包内容身份重新建立 observer 工具身份。动态依赖仍只允许该固定 LLVM 安装与 OS，其他依赖拒绝。
3. 固定 commit 物化、应用 CMake 和只观测补丁，严格比较已有 source-files/source-identity/补丁字节；生成器不改源码或计数语义。重建插件，登记实际插件/链接器/依赖 SHA256，重查所有文件未被替换后将 `ready` manifest 编译进本 checkout 的 xiao-core。
4. 工作流构建前 `cmp` 产品读取的 manifest 与 artifact 中保存的 compiled manifest；运行期继续逐文件摘要预检，插件没有任意覆盖入口。该 CI 产物清单是本次受控构建身份，不是已发布签名工具包。macOS 真实重建/插件摘要和三平台最终签收仍须中枢重新 dispatch 后回填。

固定来源 tree、282 文件摘要、统计补丁摘要均未变化，无需伪造更新 `source-files.json`/`source-identity.json`。原 236 文件来源不可证、独立来源签收 0/282 保留；新增的是产品 observer 变体与受控打包身份，引用[原风险接受](../../23a-ollvm/entry-20261213-fix2/source-risk-acceptance.json)，不扩大为来源证明或发布授权。

## Windows COFF/map 修复

实际保存映像/map 定位到 LLD `/Brepro`：PE timestamp 为内容派生值，map 却为 `Timestamp is 00000000 (Repro mode)`，既有严格绑定校验正确拒绝。只在混淆分支把链接参数改为 `/timestamp:0`，PE/map 真实时间戳均为零，保留解析、地址范围、符号来源、映像/map 内容摘要全部校验；没有放宽 verifier 或改 Runtime/ABI。临时拷贝诊断代码已移除。

[Windows 实际 CLI 复跑](windows-fix3-cli.json)使用 release Runtime；控制流、环境能力拒绝、除零均重新构建与运行，内嵌身份读回、同 seed/不同 seed、缓存及缺/坏插件/预算/零生效记录在摘要中。[Linux 实际 observer 构建](linux-fix3-observer.json)完成三样本与种子复现。[Windows 新身份失败注入](windows-fix3-injections.json)、[Linux 新身份失败注入](linux-fix3-injections.json)验证缺/错插件、零生效和 Windows 锁定发布失败后旧 EXE 保持。

## 剩余项

macOS 尚未执行本修复，固定 bottle 的运行依赖或签名/runner 不兼容必须继续报告失败，不能降级来源。全物料（每个工具/插件/SDK/补丁变体）成功重建 cache miss，以及产品接受配套身份之后的真实故障插件崩溃/非法 IR 端到端矩阵仍未齐；先前真实 opt 故障探针不冒充该产品矩阵。独立差异审阅、签名/来源闭包、断电/并发发布签收仍未完成。无 commit/push，不改 Runtime/ABI/registry/根 README 披露。
