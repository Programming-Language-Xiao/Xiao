# 23C-2B-1 macOS 新语义语料入口

本批只改探针、ollvm-probe.yml 和文档/合同检查，不改产品、Runtime/ABI、清单、限额、pass顺序，不commit/push/发布。HEAD入口42beee22。中枢commit/push后手动dispatch同分支的ollvm-probe.yml；本机没有运行macOS，合同通过不代表Apple runner实际通过。

## 探针与配置

2A probe-semantics.py 可消费固定manifest工具路径并做完整矩阵，但固定.exe命名、全矩阵/每成功项repeat及内部IR观察较重，且complete只代表执行完成，不适合作为本次CI严格预期门槛。因此新增 [probe-macos-semantics.py](probe-macos-semantics.py)，复用2A sources/control、sub-iterator、arithmetic-iterator，以及3A perf/sources/condition-no-else，不改既有原始证据。

product-arm64在现有HTTP步骤后新增独立实际CLI步骤，使用准备后的core、Runtime、macOS manifest、SDK及manifest中的固定插件（不支持任意插件覆盖）。工作区$OBF_WORK/macos-semantics必须无config祖先、无旧缓存；bun必须在PATH。Darwin输出名无.exe，带-artifact避免与源码/材料目录重名；Windows保留.exe，可作本地后续复核。本批不测macOS RSS、不用Linux /proc冒充Darwin采样。

32个首次构建：4语料×O0×8种子集；pass按既有sub/bcf/fla规范顺序提交，seed=1。每个成功混淆项再构建一次，预期17个repeat，共49次。没有新增O2或全160格，限制新增CI耗时；每构建超时380秒仅为探针等待上限，产品仍300秒/50×/64MiB/1GiB且不可变更。极端超时仍可能使整个120分钟job结束，不能保证所有runner均在时限内完成；partial回执需上传分析。

plain必须exit0，stdout分别0/0/1/1、1、13、1（每项带换行），stderr为空。成功混淆stdout/stderr/exit与对应plain逐字一致；内嵌身份的config/seed及逐函数report保存，所有所选pass的计数必须>0，sub-iterator/arithmetic-iterator的SUB须恰为1。首次必须miss，repeat必须hit且EXE SHA相同。

## 严格预期拒绝

| 语料/组合 | 预期 |
|---|---|
| control含SUB（包括三pass） | rejected，OBF-008 / zero-changed |
| 其余三语料BCF+FLA或三pass | rejected，OBF-007预算类stage |
| 其它格 | success，计数及语义/缓存断言全部通过 |

OBF-007仅接受ir-growth-or-size、pass-budget-throttled、upstream-budget-skip；不把任意资源/工具失败归为正常拒绝。真实code/stage原样写入，预期拒绝不使job失败、不算成功混淆。每个拒绝须旧EXE保持、无新正式IR、无新增成功缓存；未请求混淆辅助IR。若macOS优化结构使预期发生改变（包括三pass意外成功），先使步骤失败，保留实际返回供独立复核，不能自动调整白名单。不能把预计SUB计数或内嵌身份存在替代实际变换与执行。

## 证据与verdict

$OBF_RECEIPT/macos-semantics.json有records、complete、expected_rejections按错误码分类，以及核心/Runtime/manifest SHA。每个record含预期与实际code/stage、CLI argv/response、运行字节、EXE SHA、计数、cache_hit或拒绝保护断言；日志、复用源码及identity在$OBF_RECEIPT/macos-semantics/，步骤stdout/stderr另有顶层日志。任何中途断言/异常保存complete=false和failed记录；始终由现有always finalize/upload-artifact保留现场。早期环境失败也由步骤stderr及缺失摘要体现，不伪造complete。

finalize新增可选--require-semantics与semantics_complete/semantics_required。product_complete、real_opt_faults_complete、http_complete继续只来自原各自摘要，不改变语义。此job要求HTTP和semantics均complete，连同product/faults才使all_required_probes_complete=true；release_ready仍false。旧调用无新参数保持旧门槛，macos-arm64 job不要求新证据。semantics_complete可包含已验证的expected rejected格，绝不表示三pass已成功。

[check-contracts.py](check-contracts.py) 本地检查32格/17repeat预算、三pass分类、workflow顺序与fail-closed、9种临时verdict fixture、旧--initialize调用；临时fixture不是实际CLI证据，标记macos_executed=false。actionlint、Python编译、YAML合同日志在checks/。1D旧HTTP合同中“不含timeout-server”的断言已在当前HEAD之前过时，本批不覆写旧合同结果；新合同检查当前workflow并覆盖旧finalize HTTP参数兼容。

未验证：Apple ARM64新语料实际SUB>0、语义/身份/缓存/保护结果，三pass实际预算拒绝stage，以及总job耗时。需新dispatch artifact和run/attempt/SHA才能签收，旧23C-0/1B/Windows/WSL记录不能替代。TLS/取消/close/drain、macOS完整矩阵和性能阈值审批仍待后续；本批不批准3A阈值草案。

## 23C-4A 128×批准后的期望

2026-12-15星崽书面批准128×，原50×预期表为历史记录。control含SUB仍必须OBF-008/zero-changed；其它单/双pass预期成功。非control的BCF+FLA/三pass允许严格集合：成功且全部语义/计数/新策略身份/cache断言通过，或OBF-007且stage仅为ir-growth-or-size/pass-budget-throttled/upstream-budget-skip并通过保旧断言。理由是Apple目标的CFG和逐函数预算未实测，128×也不保证所有目标都可用；不允许OBF-008、链接/后端错误或任意结果。control BCF+FLA现在预期成功，不能仍以历史预算拒绝通过。32首次构建，最多24repeat共56次；120分钟job耗时待dispatch确认。三pass成功与预算拒绝仍分别记录，complete不代表每格成功。旧合同日志是历史，新4A合同/语法验证见threshold-128。
