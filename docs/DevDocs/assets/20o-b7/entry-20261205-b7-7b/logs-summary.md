# B7-7B 原始日志与工件摘要

完整原件在仓库根下 `target/b7-7b/`。机器证据记录归档成员路径、字节数及 SHA-256，以及每个平台的 Runtime、两把锁、工具链、教程映像与链接映射。 [机器证据](evidence.json)

## CI 与工件

| 平台 | 实际工件产生作业 | 最终作业接口 | ZIP 名称、ID 与字节数 |
| --- | --- | --- | --- |
| Windows x64 MSVC | `47399277374 / 1 / 145273006705` | `145333942803`，原日志逐字一致 | `b7-7a-Windows-47399277374-1` · `15883652946` · 81,962,400 |
| Linux x64 GNU | `47399277374 / 1 / 145273006392` | `145334046449`，原日志逐字一致 | `b7-7a-Linux-47399277374-1` · `15882455427` · 145,000,785 |
| macOS ARM64 | `47399277374 / 2 / 145333940269` | `145333940269` | `b7-7a-macOS-47399277374-2` · `15891717726` · 82,425,790 |

三份外层 ZIP 摘要与 GitHub 工件 API 和上传步骤日志一致。各自的内层 tar.gz 保存教程和性能身份、Runtime 构建日志、运行记录、源码、原生映像及可用的映射。Windows 的 20 件教程 COFF 均通过带链接证据的 `Complete` 验证，映射文件和记录中的关联映像摘要逐件吻合。Linux ELF 和 macOS Mach-O 各 20 件教程映像 `Complete`。三平台还各有 22 件性能映像及其链接映射。 [正式维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277374)

每个平台 10 个教程入口各通过 1 项，失败及忽略均为 0。两种导入在 VM 共执行 10 次，原生 O0/O3 共执行 20 次。重新核对的实际 stdout、空 stderr 和源码 SHA-256 均与冻结件一致。三平台作业还记录已执行的 B7 内核、ABI 单测和原生预检。Windows 的锁文件记录为 CRLF，Linux 和 macOS 为 LF，均匹配同一 Git 对象。 [冻结教程摘要](../entry-20261204-b7-0/tutorials.json)

维护回归第 2 次尝试的另外三个作业为 Windows 产物大小回归 `145333943378`、Linux 默认 workspace 测试 `145333943628` 和解析器及归档安全回归 `145334014779`，均成功。workspace gates `47399277248 / 1 / 145273004831` 成功，日志记录 fmt、Clippy、锁、文档报告、覆盖率、benchmark 与驱动自检和测试。 [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277248/job/145273004831)

Linux 默认测试作业的 B1 计数守卫通过 28/28，VM 精确入口通过。三平台的原生作业各通过 B1 原生精确入口，由对应的 CI 计数判断验证 20 个入口和 17 个资源证据。 [Linux 默认测试作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277374/job/145333943628)

较早 HEAD `73b4af59` 的维护回归 `47380057897` 第 1 次尝试在 macOS 作业 `145205422335` 的 B7 性能步骤失败，B7-7A 回执保留 HMAC 原生 O0 翻倍比 3.097。该提交的 workspace gates `47380057902` 成功。最终 HEAD 的维护回归第 1 次尝试缺 macOS runner，作业 `145273006534` 在执行步骤前取消，GitHub 注释记录宿主容量限制。第 2 次尝试的 macOS 作业取得 runner 并完成。 [旧运行](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47380057897/job/145205422335) · [取消作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277374/job/145273006534) · [B7-7A 性能记录](../entry-20261204-b7-7a/README.md#性能与-rss)

## 三平台性能

| 宿主 | 组合 / 样本 | 正式操作窗（ms） | 最大批耗时（s） | 最大倍增比 | 最大完整宿主调用上界（ms） | 最大 RSS 增量，按 hash / hmac / csprng / aead / tls 排列（MiB） |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Windows | 33/33 · 165 | 75.000～78.307 | 0.377 | 2.122 | 5.335 | 9.625 / 9.539 / 9.422 / 21.891 / 9.535 |
| Linux | 33/33 · 165 | 75.000～78.336 | 0.352 | 2.862 | 3.466 | 7.191 / 7.250 / 4.438 / 27.188 / 4.438 |
| macOS | 33/33 · 165 | 75.001～78.134 | 0.339 | 2.808 | 5.450 | 6.891 / 6.672 / 1.375 / 67.234 / 3.000 |

复核逐个比对报告记录的 495 个批次、样本输出摘要和源身份。非 TLS 为 32→64 KiB，HMAC 一轮只计一次签名。TLS 为 4→8→16 KiB 的离线记录接纳，外部传输等待均为 0。完整调用上界含内部检查点和系统调度，含熵调用单列的最大值依次为 5.335 / 0.385 / 3.317 ms，熵等待单独归因仍待完成。macOS AEAD 64 KiB 应用已签收的 16 MiB 余量，15 个样本中两个超过原 64 MiB，最大 67.234 MiB。 [性能口径与余量](../entry-20261204-b7-7a/README.md#性能与-rss) · [冻结预算](../../../20o-b7-0-freeze.md#八候选依赖与预算验证)

## Windows 本机 C ABI 与 HMAC

以最终 HEAD 重新构建独立 Windows 发布 Runtime，静态库 SHA-256 为 `84fdae994ae6e6390eba0b70b194aca72592eef44756f87cba4f0b5178191d1d`。SEC 探针与 B7-6B C 探针普通运行退出 0，覆盖状态 0/1/2/3/6、16 字节槽、三种句柄标签、跨线程和缺能力零时钟及熵调用。取消路径返回状态 8、`X09-DRIVER-001`，旧输出槽为 42，进程退出 2。 [SEC 探针源](../entry-20261204-b7-sec/probes/c_abi.c) · [B7-6B 探针源](../entry-20261204-b7-6b/probe.c)

同一静态库的 COFF 反汇编中，`verify_with_backend` 调用 `subtle::ConstantTimeEq`。比较函数按长度控制循环，逐字节以 `sete` 和无条件累积求结果。该本机静态库和 CI 库分别记录摘要，最终 CI 各发布候选的比较路径尚待完整复核。 [反汇编提取入口](../entry-20261204-b7-sec/probes/coff_hmac.py) · [原审观察](../entry-20261204-b7-sec/README.md)

## 依赖终审

用 cargo-audit `0.23.0` 对固定 RustSec 提交 `8dd68b7c17215d78c6e099d5b13e1443128276df` 离线扫描。快照包 627,871 字节，SHA-256 为 `cc145fe0bc66f6b08c994ee5f7dad3ab242879c20a617bd827547b2e23f4557b`，解析公告 1,597 条。快照较 B7-0 的 `7a3b44c6` 更新了上游公告内容。 [固定提交](https://github.com/RustSec/advisory-db/commit/8dd68b7c17215d78c6e099d5b13e1443128276df) · [原候选审计](../entry-20261204-b7-0/advisories.json)

| 锁 | 包数 / registry 包数 | RustSec 漏洞 / 提示 | 退出码 |
| --- | ---: | ---: | ---: |
| 产品 workspace | 102 / 78 | 0 / 0 | 0 |
| 产品 benchmarks | 100 / 77 | 0 / 0 | 0 |
| B7-0 首选候选 | 27 / 26 | 0 / 0 | 0 |
| B7-0 RustCrypto 对照 | 23 / 22 | 0 / 0 | 0 |
| B7-0 OpenSSL 对照 | 19 / 18 | 0 / 0 | 0 |

cargo-audit 仅匹配 RustSec 的 crate 公告。B7-0 因 `CVE-2026-84782` 淘汰 vendored OpenSSL 3.6.3 的独立上游裁定仍适用。三平台产品图均使用显式 ring provider，未引入 OpenSSL 或 AWS-LC。 [候选取舍](../entry-20261204-b7-0/candidates.json)

双锁共 80 个去重后的精确 registry 版本。单独查 crates.io sparse index，锁内校验和与已核对的索引记录相符，撤回项为 0。每个 crate 的包摘要与锁一致，逐项记录许可证表达式及原文摘要，164 件原文归档于 `target/b7-7b/supply/licenses.zip`。主要许可为 ring 的 Apache-2.0 AND ISC、subtle 的 BSD-3-Clause、rustls 的 Apache-2.0 OR ISC OR MIT、rustls-webpki 的 ISC、webpki-roots 的 CDLA-Permissive-2.0，以及 zeroize 的 Apache-2.0 OR MIT。根包源码摘要与 B7-0 冻结值一致。 [候选许可证原文](../entry-20261204-b7-0/probe/licenses.zip) · [终审记录](evidence.json)

以 `cargo tree --frozen` 分别解析三平台正式构建和含 dev 边的目标图。两份锁各有 9 个 registry 包未进入这些图，仍计入公告、撤回及许可证扫描。它们是 `aho-corasick 1.1.5`、`wasi 0.11.1+wasi-snapshot-preview1` 和七个其他 Windows 架构或工具链的 `windows_* 0.52.6`，逐条见机器证据。两份锁的 `[[patch.unused]]` 均为空。 [锁与依赖图](evidence.json)

首选候选与每份产品锁共享 22 个版本及对应校验和。另四个候选项在产品锁使用既有版本，分别为 `cc 1.12.0 → 1.5.1`、`find-msvc-tools 0.1.16 → 0.1.14`、`libc 0.2.191 → 0.2.189`、`rustls-pki-types 1.16.0 → 1.15.1`。双锁均含 `zeroize 1.9.2`、`rustls 0.23.48`、`rustls-webpki 0.103.17`、`webpki-roots 1.0.12`。三平台反向图均显示 `ureq 3.4.2` 为合并 `tls12` 和 `logging` 的来源。 [终审及 SEC-001 整改](../../../20o-b7-closeout.md#sec-001-整改)

## 原件索引

| 工作区归档 | 内容 |
| --- | --- |
| `target/b7-7b/ci/` | 三平台原始 ZIP、GitHub API 响应、作业日志和按成员复核的 `platforms.json` |
| `target/b7-7b/supply/` | RustSec 固定归档、五份审计原始输出、三目标 cargo 图、逐包许可证及索引审计 `supply.json` |
| `target/b7-7b/local/` | 最终 HEAD 的 Windows 发布库构建日志、C 探针、HMAC 反汇编和 `local-probes.json` |
| `target/b7-7b/gates/` | 文档、UseDocs、layout、覆盖率及差异检查日志 |

文件路径、字节数与摘要见 [evidence.json](evidence.json)。原始 CI ZIP 也可按工件 ID 下载。

本地 docs、UseDocs、layout、覆盖率和 Git 空白检查均退出 0。公共 API 文档覆盖率为 6,518/6,518（100.00%），全仓为 14,085/15,573（90.45%）。 [本地门禁结果](evidence.json)
