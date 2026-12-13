# B8-0 HTTP 探测与冻结回执

**候选待中枢签收。** 入口 PR #8 合并树为 `df03fe0a` / `0683e999`。冻结件逐项对应 B8-0 计划的 15 条。已有语义包括 `network` 位 3、B3 运行控制与 B7 TLS 1.3 客户端。 [人读契约](../../../20o-b8-0-freeze.md) · [机器契约](freeze.json) · [前置 B7 签收](../../20o-b7/entry-20261206-b7-final/signoff.json)

## 候选与差异

| 候选 | 直接特性与许可证 | Windows x64 | Linux x64 | macOS ARM64 | 结论 |
| --- | --- | --- | --- | --- | --- |
| Hyper 1.13.0 | 关闭默认特性，启用 client/http1/server，MIT | MSVC release 链接与构造探针通过 | Arch WSL GNU release 链接与构造探针通过 | Arch WSL clang/LLD 22.1.8、12.3 SDK 交叉链接生成 arm64 Mach-O | 首选继续探测。需要严格 framing 接口。 |
| Actix HTTP 3.22.3 | 关闭默认特性，零可选特性，MIT OR Apache-2.0 | release 链接通过，codec 构造退出 101 | release 链接通过，codec 构造同样退出 101 | 同工具链交叉链接生成 arm64 Mach-O | 对照。需解决解析严格性和定时任务运行时耦合。 |

三平台记录实际 Rust/Cargo 1.96.0 的版本与二进制摘要、release 目标、锁、探针源码、闭包、feature 图、链接产物格式及摘要。macOS 是交叉构建，待 Mac 本机执行。Hyper 探针覆盖低层 HTTP/1 双角色构造和消息对象，Actix 探针覆盖相应 codec 的构造尝试。HTTP 报文互操作、Xiao 承载、TLS 接线与安全断言属于后续产品验收。 [候选与工具](candidates.json) · [逐次原始日志](logs/probe-raw.zip)

Hyper 发布包的 server 端在解析内部折叠同值 CL 并忽略 TE+CL 中的 CL，client 遇 TE 会移除 CL，块解码也允许扩展和 Trailer。普通应用头表来不及观察原始歧义。`pipeline_flush(false)` 是刷新配置。继续探测以成熟库可提供的严格解析接口为前提。 [Hyper 发布源码提交](https://github.com/hyperium/hyper/tree/55247767429fb29753f724b467869aa6203db532/src/proto/h1)

Actix HTTP 的请求端拒绝重复 Host/CL/TE 和 TE+CL，块扩展、Trailer 仍可被解析，响应侧需证明对称约束。两个低层 codec 初始化都会经过 `ServiceConfig` 的 DateService，后者生成本地定时任务。构造探针记录了 `spawn_local` 对 Tokio LocalSet/LocalRuntime 的要求。两份锁均使用 httparse 1.10.1，原始行边界也须在解析器规范化前审定。现有包管理器的 ureq 3.4.2 保留为参考。 [Actix 发布源码提交](https://github.com/actix/actix-web/tree/afb1aacacd1ac8722813b632458cc2412615f571/actix-http/src) · [供应链与源码锚点](candidates.json)

## 公告与许可

独立锁的 registry 闭包分别为 14 和 52 个包，去重后 58 个。锁定的发行包 SHA-256 与实际 `.crate` 字节及 sparse index 一致，撤回 0。许可证由随包声明和原文复核，`impl-more 0.3.11` 随包有 SPDX 声明，原文从发行包声明的确切上游提交获取。维护证据记录两库公开仓库近期推送及发布状态。 [源码、feature、许可证](candidates.json) · [许可证原文及索引](logs/supply.zip)

RustSec 快照 `7720381ba9643c278c87f0a39c94c5e129d1522d` 的两锁扫描各 0 漏洞、0 提示。GitHub 精确直依赖版本查询各 0 个已发布匹配项。报告保留历史公告的受影响包、版本范围、严重度和修复版本，下一次须按产品静态闭包重扫。 [公告和复扫入口](advisories.json)

## 失败与重试

- 初轮 Hyper 探针的值借用及 Actix 探针的 Response 用法编译失败。修正探针后，Actix 再显示 HttpService builder 需要泛型参数，改用直接 codec 构造。最终两锁在三个目标均链接成功。
- WSL 离线尝试曾缺索引，随后 Actix 的 sparse index 下载超时。用 Windows 经 `--locked` 获取的 crate/索引副本填充两个独立 WSL Cargo 缓存，复跑 Linux 和 macOS 目标。网络、编译和运行错误都按原尝试保留。
- Actix 的构建通过，Windows/Linux 实际运行都因定时任务初始化退出 101。保留失败用作选型证据。 [尝试索引](candidates.json) · [原始输出与各轮源码](logs/probe-raw.zip)

## 教程与复算

同一篇草案含客户端和服务端两章，固定回环 HTTP、隔离 HTTPS 和单次服务端交换三个源码/黄金。HTTPS 复用已绑定摘要的 B7 测试证书，服务端端口 0 由隔离驱动获取。三平台 VM/O0/O3 的执行和逐字结果待产品批。 [双章草案](tutorials/docs/UseDocs/library/http.md) · [固定源、黄金和能力](tutorials/fixtures.json)

从仓库根运行以下命令。复算使用 Python 3.11+，读取本机 Git 基线和已有原件，无需联网。

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b8/entry-20261207-b8-0/verify.py
bun run check:docs
bun run check:usedocs
bun run check:layout
cmd /c git diff --check
```

候选复跑从仓库根调用 `probe/run.py <候选> <目标> <独立缓存及 target 根> <新的日志目录>`。候选为 `hyper` 或 `actix-http`，目标分别为 `x86_64-pc-windows-msvc`、`x86_64-unknown-linux-gnu` 和 `aarch64-apple-darwin`。工具使用 Rust 1.96.0。WSL 可用已锁定 registry 副本和 `--offline`，Windows/Linux 的 Actix 原样复跑应保留烟测退出 101。macOS 交叉复跑从装有 clang/LLD、arm64 Darwin Rust 标准库和 12.3 SDK 的 Linux 宿主执行 `bash probe/macos-cross.sh <候选> <SDK 路径> <独立缓存及 target 根> <新的日志目录>`，脚本路径以本目录为准。 [构建记录](logs/probe-raw.zip) · [验证记录](logs/verification.json)

## 待签收

中枢确认协议/API/限额和本次选型。进入产品依赖批准前，先补成熟实现的严格 framing 证据，保留唯一解析权威，审定跨平台可取消 DNS 和 B3/B7 接线。产品后续需完成 macOS 本机执行、实际能力及载体/闭包、三后端教程与独立 HTTP 安全审阅。TLS 服务端有独立 B7 前置。 [审阅计划与阻断条件](../../../20o-b8-0-freeze.md#八独立审阅和签收)
