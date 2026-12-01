# 20O-B3-7D 最终矩阵与 B4 交接

本批判定为 **受限交接**。macOS 缺 `time`、`args`、`cli`、`fs` 的普通发布性能证据，共 153 个组合、765 批。根据 B3-7 规划 §四、§八和总规划 §B3-7，六个 registry 状态候选均未达到升级条件，实际状态均为 `planned`，状态差分为空。B4 交接单提供已证契约和待补证前置，公共收口与 B4 开工由调度中枢裁定。[收口规划](../../../20o-b3-7-closeout-plan.md) · [逐项判定](closeout.json) · [原登记评审](registry-review.json)

D 基线为 `9ceb281142bf40e568954ac10941ed4f0dc0e23f`。C 本机证据来自 `24e7d6af`，维护回归来自 `07b6502f`。Git 对象核对将本机与 CI 的差异定位到 A 说明补记，C 至 D 的产品、教程、工作流、锁与工具一致。生成器为 **28**，归档索引为 **1.1**，Runtime ABI 为 **1.20**，标准库接口为 **1**。[源码身份](identity.json) · [D 证据索引](evidence.json)

## 六模块矩阵

资源按 C 批 Windows 与 Ubuntu WSL 精确入口计数，共享原生边界入口在 args 和 cli 各计一次。三平台格依次列出每模块双导入的 VM、O0、O3 教程及载体覆盖。性能数为独立进程批次，COFF 数为 Windows CI 逐件产品验证结果。[资源原件索引](resources.json) · [性能五批索引](performance.json) · [三平台逐件索引](platforms.json)

| 模块 | 资源 Windows / Linux | 性能 Windows / Linux / macOS | 三平台教程与载体 | 教程黄金 | Windows COFF Complete |
| --- | ---: | --- | --- | --- | ---: |
| `time` | [6 / 6 通过](resources.json) | [315 / 315 通过，macOS 缺 315](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [80 字节，另有时钟和权限探针](tutorials.json) | [6 教程 + 4 载体](platforms.json) |
| `args` | [9 / 9 通过](resources.json) | [105 / 105 通过，macOS 缺 105](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [54 字节，原生首行按启动路径派生](tutorials.json) | [4 教程 + 4 载体](platforms.json) |
| `cli` | [4 / 4 通过](resources.json) | [195 / 195 通过，macOS 缺 195](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [58 字节](tutorials.json) | [4 教程 + 4 载体](platforms.json) |
| `fs` | [8 / 8 通过](resources.json) | [150 / 150 通过，macOS 缺 150](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [32 字节，退出后复查目录](tutorials.json) | [4 教程 + 4 载体](platforms.json) |
| `env` | [15 / 15 通过](resources.json) | [210 / 210 / 210 通过](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [55 字节，受控快照](tutorials.json) | [4 教程 + 4 载体](platforms.json) |
| `log` | [13 / 13 通过](resources.json) | [45 / 45 / 45 通过](performance.json) | [各 2 / 2 / 2 通过](platforms.json) | [103 字节，另有时区复跑](tutorials.json) | [4 教程 + 4 载体 + 12 专项](platforms.json) |

六个模块共核对 12 种导入写法、16 个导出、15 个包装器及一个纯 Xiao 导出。A-FIX 落入六条正式教程路径与两条独立测试路径后，登记的 `code`、`tests`、`usedocs` 分别为 18、22、16 项。Windows A-FIX 的六条 VM、两条受控原生命令都是 1/0/0，八份原生回执为 COFF `Complete`。[登记与导出](registry-review.json) · [A-FIX 原始命令](a-fix-logs.zip)

macOS 的教程和受支持的载体差分走原生作业。该作业日志也能逐名对照 Windows/Linux 同名资源用例中的 time 4/6、args 5/9、cli 0/4、fs 6/7、env 11/15、log 10/13。其余同名资源专测缺独立通过行，矩阵资源栏记录已观察范围。三平台教程均各执行 12 次 VM 导入及原生每档 12 次，time 的两件边界产物另计。Windows CI 的 54 件教程及载体产品和 12 件 log 专项均复核为 COFF `Complete`。载体 28 件中有 4 件为 `mixed`。CI 载体包封存了各件 PE、map、LLVM 与产品回执，独立 Clang 链接命令来自本机复跑的 `logs/c/windows-carrier-native.zip`。[资源命中清单](evidence.json) · [平台与 COFF 证据](platforms.json) · [原件清单](archive-large-files.json)

CI 结果为维护回归 `46510958596/2` 六作业成功。原始产物的作业与尝试号为 Windows `142174103220/1`、Linux `142174103010/1`、macOS `142198034737/2`、默认 Linux `142174102902/1`。B1 复算出 20 个产品入口、9 个契约测试、18 项资源、四路精确入口和 28 项守卫。守卫有四次接纳、22 次退出 1 及两次退出 101。历史 F10 的 721 条保持原身份，当期关闭。[CI 运行元数据](logs/c/ci/run-2.json) · [B1 对账](b1.json)

## 受限项与归属

| 受限项 | 已观察与未证范围 | 承接 |
| --- | --- | --- |
| macOS `time` | VM、原生 O0、O3 各缺 105 批，共 315 批。正式负载包括 UTC、单调钟、格式与真实 sleep | B3 性能与维护回归所有者 |
| macOS `args` | 三种后端各缺 35 批，共 105 批。负载包括程序名、argv 及快照预算边界 | B3 性能与维护回归所有者 |
| macOS `cli` | 三种后端各缺 65 批，共 195 批。负载包括四种分隔位置和总字节边界 | B3 性能与维护回归所有者 |
| macOS `fs` | 三种后端各缺 50 批，共 150 批。负载包括原子写、枚举、删除、排他重命名和元数据 | B3 性能与维护回归所有者 |
| 能力预检时机 | 源码 VM 与 `.xiaoc` 在调用时交付可捕获的 026，未捕获退出 3，已提交效果保留。`.xar` 在索引预检时报 026、退出 2、零用户事件 | 语言与运行入口所有者 |
| 动态间接调用绑定 | 额外位置实参、未知关键字、重复绑定可被接纳，缺参触发 `X06-RUNTIME-001`、退出 3。拒绝阶段与稳定诊断待裁定 | 语言调用绑定所有者 |
| 并发同源原生 | 并发值边界与 `mixed-concurrency` 回放已有 VM 证据。三平台原生 O0/O3 组合仍为不可验证，保留 LLVM `Unsupported` 与跳过凭据 | 语言与 LLVM 原生后端所有者 |

四项 macOS 性能沿用中枢授权的受限交接。其余 459 个性能组合的 2,295 批已重算中位数、驻留高水位增量和适用翻倍比。三项 B3-6 受限沿用原裁定。机器回执逐项列出已观察值、缺口、原尝试、证据路径和复验命令。[C 性能回执](README-C.md) · [B3-6 裁定与补证](../entry-20261130-b3-6/README-E.md) · [逐项限制](closeout.json)

## 首败与复验

- A 两端首探针退出 101。Windows 第三轮六个原生 Cargo 入口通过，采集器因链接 map 路径退出 1，第四轮复验通过。[A 回执](README-A.md) · [A 原始日志](logs.zip)
- A-FIX 文档门禁因回执缺入链退出 1，补索引后退出 0。B 是只读对账，登记的两个路径缺口随后由 A-FIX 关闭。[A-FIX 日志](a-fix-logs.zip) · [B 回执](README-B.md)
- C 首次 CI 的 macOS 作业取消，日志接口返回 HTTP 404。第二次补齐该平台教程、载体及 env、log 性能，原作业元数据与下载失败仍可查。[首轮](logs/c/ci/run-1.json) · [下载失败](logs/c/ci/jobs/142174103100.log.stderr) · [复验](logs/c/ci/run-2.json)
- C 两端三个 ABI 精确名初次零命中，补全模块路径后通过。args/cli 共用原生边界初次缺前置产物，退出 101，恢复封存原件后通过。Windows VM argv 翻倍比从首轮约 3.251 到独占复验约 2.632，两轮各保留五批，首轮见 `logs/c/retries.zip`。文档首败和临时索引空白检查也保留原始退出。[资源逐例](resources.json) · [采样原件清单](archive-large-files.json) · [文档与索引检查](logs/c/gates-windows.zip)
- A 清单中的说明来自 `c2a29344`，后续有 CI 补记。C 清单中的说明可以从提交正文按 `入库策略` 附录边界逐字节复算。各关键 JSON 以固定 Git 对象、归档清单和独立复算做交叉核对。大包按 C 批在本机和 CI 留存，证据索引记录当前可复核的字节数和摘要。[A 清单](archive-manifest.json) · [C 清单](logs/c/archive-manifest.json) · [D 摘要及失败索引](evidence.json)
- D 的前三轮复算各退出 1。第一轮发现 C 版本字段采用数字数组，第二轮检查到旧性能样本缺逐次纳秒字段，第三轮发现早期探针与超阈值样本属于不同目录。按实际版本、样本格式与尝试目录复算后通过。[D 验证日志索引](doc-gates.json)

## 机器交接与门禁

两个交接单共用模式版本、源提交与 tree、受限状态和矩阵路径。六条模块记录含规范名、别名、公开签名、运行版本、逐导出最小能力、教程掩码、错误触发及优先级、适用退出码与可捕获性、限额及口径、带摘要的证据和限制归属。状态候选及模块专项回滚条件见最终矩阵。[B4 JSON](b4-handoff.json) · [B4 TOML](b4-handoff.toml) · [状态判定](closeout.json)

工作区测试、Clippy、fmt、文档、布局、UseDocs、覆盖率和 Git 空白检查逐命令保存原始输出与退出码。两种交接单解析后比较字段和值。自反例使用临时副本，逐例记录进程退出码和审计前后摘要。[命令与日志](doc-gates.json) · [自反例](self-negative-result.json) · [复算入口](audit-d.py)

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --verify
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --self-test
```

## 审计工具编码修复

本地复算 `audit-d.py --verify` 时，`tools/gates/b3-carrier-audit.py` 的 `normalized` 只接受 UTF-8，Windows 子进程的本地化 stderr（GBK 字节 0xa1）导致解码失败。改为先按 UTF-8 解码、失败回退 `gb18030`（`errors="replace"`），不影响正常 UTF-8 路径与已归档摘要。

修复后复算仍被 `guard_bodies` 拒绝：它要求当前 `maintenance-regression.yml` 与 E 批封存的 CI_HEAD 逐字节一致，而 B3-6 之后该工作流已加入 carrier 步骤并调整超时，E 的守卫自检只能在其 CI_HEAD 上下文复跑。D 的 `doc-gates.json` 是 D 生成时（工作流尚未变更）的原始记录；该绑定限制不影响 D 已归档证据。


本地复算 `audit-d.py --verify` 时，`tools/gates/b3-carrier-audit.py` 的 `normalized` 只接受 UTF-8，Windows 子进程的本地化 stderr（GBK 字节 0xa1）导致解码失败。改为先按 UTF-8 解码、失败回退 `gb18030`（`errors="replace"`），不影响正常 UTF-8 路径与已归档摘要。复算结果见提交记录。
