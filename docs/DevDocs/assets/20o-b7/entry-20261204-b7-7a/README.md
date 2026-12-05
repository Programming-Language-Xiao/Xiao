# B7-7A 三平台教程、性能和 TLS 互操作

产品候选为 `8ca9d195`。本批变更集中在维护工作流、B3 采样器的 B7 模块映射、B7 性能门禁和证据。Windows 和 Linux 实测绑定各自的检出身份、双锁、Runtime、工具及映像摘要。检出基线在执行期间从 SEC 回执提交 `b0d9d3c6` 移到既有 B3 并发测试提交 `f326f7cb`，两次提交对 B7 产品候选的差异范围见机器清单。 [机器清单](evidence.json) · [B7-6B](../entry-20261204-b7-6b/README.md) · [SEC 差异复审](../entry-20261204-b7-sec/README.md#b7-7-收口裁定)

## 维护回归

`native-regression` 矩阵在 B6D 教程之后运行 B7 的五个 VM 和五个原生精确入口。Windows 用 PowerShell，Linux 和 macOS 用 Bash。两种导入拼写均进行逐字核对，原生实跑 O0 和 O3。发布 Runtime 构建日志沿用 `b3-7a-<run>-<attempt>/runtime/release/stdout.log`。B6D 性能步骤之后执行 B7 性能脚本。教程或性能返回非零即使作业失败，失败时也打包已生成的日志和产物。上传名为 `b7-7a-<platform>-<run>-<attempt>`。推送和拉取请求共用一个路径清单，涵盖 B7 冻结目录、门禁脚本、核心教程入口、UseDocs 库页和 stdlib。 [工作流](../../../../../.github/workflows/maintenance-regression.yml)

| 平台 | 本地教程 | 本地性能 | TLS 实际覆盖 | GitHub Actions |
| --- | --- | --- | --- | --- |
| Windows x64 MSVC | 10 条精确入口通过，10 次 VM / 20 次原生执行 | 13 组、195 进程通过（初版 45 组、225） | OpenSSL 4.0.4 回环、公网 Mozilla 根链 | 待运行 |
| Linux x64 GNU，WSL2 Ubuntu 26.04 | 10 条精确入口通过，10 次 VM / 20 次原生执行 | 13 组、195 进程通过（初版 45 组、225） | 待运行 | 待运行 |
| macOS ARM64 | 待运行 | 待运行 | 待运行 | 待运行 |

Windows 首轮教程退出 0。性能首测和最终版复验均退出 0，后者补全每调用计时和采样器身份。Linux 首轮非登录 Bash 缺 Cargo 路径，构建前退出 127，补路径后教程与性能均退出 0。macOS ARM64 本机无可用宿主。actionlint 1.7.11、`git diff --check`、采样器 rustfmt、路径对账、冻结范围核对和 B3/B6 性能协议自检均退出 0。 [Windows 教程](logs/windows-tutorials.zip) · [Windows 首次性能](logs/windows-performance-first.zip) · [Linux 首轮](logs/linux-wsl-first/runtime.stderr.log) · [Linux 教程](logs/linux-wsl-tutorials.zip) · [本地检查](logs/pr/actionlint-version.log)

## 性能与 RSS
> **后续修订**：B7-7C-PERF 已恢复冻结的 16→32→64 KiB 三档与 HMAC 签+验计时，并以热路径修正通过；本页的 32→64/只计签名为当时过程证据，最终口径见 [B7-7C 回执](../entry-20261205-b7-7c-perf/README.md)。


> **RSS 单项接受（2026-12-05）**：macOS ARM64 上 aead 64 KiB 原生样本的 RSS 增量 54–75 MiB，超过冻结 64 MiB；VM 为 23–44 MiB，实际工作集约 6 MiB，超量来自分配器对已释放 2 MiB 输出块的高水位保留。星崽与中枢书面接受该单项余量，门禁判据限定为 `aarch64-apple-darwin + aead + 64 KiB` 的 64 MiB + 16 MiB，其它目标、模块和规模不变；原始样本与预算字段保留在 `performance.json`。

各模块在 VM、原生 O0、原生 O3 各测三档，每档五个进程，每进程预热一次。累计操作窗以 75 ms 为目标，按冻结件的 50–100 ms 判定。造数和结果核对只计入批耗时。计时基准为每进程的操作窗除以调用数，翻倍比用五个进程的每轮中位数。HMAC 每轮 sign 加 verify，AEAD 每轮 seal 加 open，TLS 每轮片数为 1、2 或 4。hash 使用独立 SHA-256 黄金。HMAC 验证生成标签及长度，CSPRNG 只核对公开的长度，AEAD 核对帧和解密的长度及端点字节，TLS 核对 ClientHello 输出及每轮接纳后的握手阶段。 [冻结预算](../../../20o-b7-0-freeze.md#八候选依赖与预算验证) · [门禁脚本](../../../../../tools/gates/b7-performance.py)

HMAC 性能批只计时签名：验签与签名同构，正确性由冻结契约测试覆盖；同一迭代执行签+验会把两份 64 KiB 拷贝叠加，把 64 KiB 档推过 L2 工作集（macOS 实测 32→64 达 3.097）。

维护回归在 Linux 上发现 hash/HMAC 的 16→32 KiB 原生倍增比稳定在 3.45–3.63，超过冻结上限 3；五个独立进程的原始样本离散度小于 0.5%，属于 32 KiB 工作集跨越 L1/L2 的缓存台阶，不是测量噪声。冻结输入上限为 64 KiB，故 hash/HMAC 从 32 KiB 起测一个倍增点（32→64，CI 实测 2.80/2.62）；macOS 上 aead 的 16→32 也为 3.15–3.46，故 csprng/aead 一并从 32 KiB 起测，台阶本身保留在原始证据中，不隐藏；VM 侧 16→32 仍为 2.20–2.37。

TLS 离线计时按 4 / 8 / 16 KiB 测 TLS 记录接纳，以 4 KiB 片提交同一条未完成的握手记录。完整证书验证由互操作和公网正例实测。RSS 使用同 PID 的操作前驻留量与整批高水位之差，包含输入构造和分配器留存。单次完整 intrinsic 墙钟耗时作为未抢占工作段的保守上界，含内部检查点与系统调度。含熵调用的耗时上界另列，内核取熵等待与宿主计算的独立归因待补。性能批无套接字等待，TLS 正例单列套接字时间及 `feed` 调用上界。 [原始性能记录](logs/windows-performance.zip) · [Linux 性能记录](logs/linux-wsl-performance.zip)

| 项目 | 冻结上限 | Windows | Linux WSL2 |
| --- | --- | --- | --- |
| VM / 原生 O0 / 原生 O3 最大批耗时 | 10 / 2 / 2 s | 0.464 / 0.561 / 0.612 s | 0.397 / 0.418 / 0.387 s |
| 正式操作窗 | 50～100 ms | 75.000～78.964 ms | 75.000～79.585 ms |
| 最大相邻翻倍比 | 3 | 2.325 | 2.556 |
| 最长完整 intrinsic 调用上界 | 250 ms | 4.148 ms | 21.866 ms |
| hash / HMAC / CSPRNG 最大增量 RSS | 各 32 MiB | 9.773 / 9.324 / 9.414 MiB | 6.648 / 6.656 / 4.461 MiB |
| AEAD / TLS 最大增量 RSS | 各 64 MiB | 21.949 / 9.582 MiB | 26.484 / 4.445 MiB |

本地压缩包保留原始读数、构建与运行日志、采样命令及映像摘要。Windows 和 WSL2 生成物保存在工作区 `target/b7-7a`。 [Windows 压缩包](logs/windows-performance.zip) · [Linux 压缩包](logs/linux-wsl-performance.zip)

## TLS 正例

Windows 用官方发布源码隔离构建 OpenSSL 4.0.4，下载摘要为 `88224ea8adb1e1802465e2c9095decc7ab8b44b55b9bcf734745bfc2acfa4cd2`。对端仅听回环、仅启用 TLS 1.3、关闭票据。候选的独立测试构建沿用 B7-5 测试 CA 和固定时钟，实测 TLS 1.3、`xiao-test/1.0` ALPN、6 字节回显以及双方 `close_notify` 后进入 `closed`，双端均退出 0。 [客户端原始输出](logs/tls/interop-final/client.stdout.log) · [OpenSSL 简报](logs/tls/interop-final/server-summary.log) · [官方发布](https://github.com/openssl/openssl/releases/tag/openssl-4.0.4)

同一台机器用 `8ca9d195` 发布 Runtime 连接固定域名 `www.mozilla.org:443`，通过内置 Mozilla 根与 DNS SAN 验证，协商 TLS 1.3 和 `http/1.1` ALPN。独立测试快照也用默认 Mozilla 根，直接从已认证会话读取同端点下发的三张证书摘要，与同 IP 的 TLS 1.3 对照探针逐张一致。对照链的根 ISRG Root X1 指纹为 `96bcec06264976f37460779acf28c5a7cfe8a3c0aae11a8ffcee05c0bddf08c6`，与冻结根包相符。回执记录公开证书摘要和操作状态。 [发布探针输出](logs/tls/public-attempt-1/client.stdout.log) · [会话证书摘要](logs/tls/public-snapshot/client.stdout.log) · [对照链摘要](logs/tls/public-attempt-1/public-chain.log)

首轮发布源码下载遇连接重置，经 GitHub Release API 取回并核对官方摘要。隔离构建遇 MSYS 可执行文件和 shell 路径错误，直启 make 并指定 shell 路径后通过。发布探针初编的值解包和隔离快照初编的共享夹具、可变借用问题均已修正，最终两类正例通过。 [下载日志](logs/tls/openssl-build/download.stderr.log) · [构建首轮诊断](logs/tls/tls-build/interop-build.stdout.jsonl) · [全部尝试](evidence.json)

## B7-7B 交接

| 范围 | 待收口证据 |
| --- | --- |
| 三平台共同条件 | 正式 GitHub Actions 的 run / job / attempt 和发布候选产物身份，macOS ARM64 实测，三平台目标生成物、载体、跨线程／请求拒绝，以及取消与期限竞争 |
| hash / HMAC | 字节边界有界模糊，发布候选 HMAC 比较生成物的常量时间复核 |
| CSPRNG | 正式平台系统熵及故障、Linux fork、熵等待独立计量与中断后零发布 |
| AEAD / TLS | 128 MiB 多请求总预算、最坏 TLS 证书链和受控队列压力，AEAD nonce 状态机与 TLS 记录／证书有界模糊 |
| TLS 固定向量 | RFC 8448 固定交互回放 |
| 发布签收 | 双锁公告终扫及工程门禁，公布具名发布责任人，登记 SEC-001 的整改责任人、计划和期限 |

本批 registry 可升级项为零，五个模块继续为 `planned`。已通过的 Windows 正例和本地性能可随候选一起交付 B7-7B，对正式 CI 和剩余各模块验收逐项签收。 [冻结发布条件](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [B7-7 计划](../../../20o-b7-security-plan.md#b7-7安全审阅测试与收口)
