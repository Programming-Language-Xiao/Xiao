# B7-0 探测与冻结回执

**冻结候选待中枢签收。** 主库基线 `1c73064fc4f21b9b9ac1e2b32482840432d87bd5`，B6 已收口。机器件含五个模块、22 个签名及逐入口错误顺序，能力、ABI、编号和登记均是候选。独立安全审阅和产品依赖审计将由后续批次出具证据。 [冻结契约](../../../20o-b7-0-freeze.md) · [冻结 JSON](freeze.json) · [B6 交接](../../20o-b6/entry-20261203-b6d/b7-handoff.json)

## 平台与闭包

| 目标 | 首选组合 | RustCrypto 对照 | OpenSSL 3.6.3 对照 |
| --- | --- | --- | --- |
| Windows x64 MSVC | release 二进制，`--locked` 运行通过 | 首次探针 API 错，修正后运行通过 | vendored 构建两次失败，分别为 Perl 缺模块和 MSYS Perl 路径不兼容 |
| Linux x64 GNU | Arch WSL，`--locked` 运行通过 | 首次探针 API 错，修正后运行通过 | Arch WSL，静态 vendored 上下文探针执行通过 |
| macOS ARM64 | Windows 宿主 `cargo check --locked` 交叉通过，含 ring 本机对象编译，原生链接和运行待补 | Windows 宿主 `cargo check --locked` 交叉通过，原生链接和运行待补 | 仅目标解析，已淘汰 |

首选烟测包含 NIST SHA 三个向量、RFC 4231 三个完整 HMAC、RFC 8439 精确密文/tag 及变更标签拒绝、OS 取熵及无 socket 的 TLS 1.3 ClientHello。TLS 证书验证、互操作、资源与时间，以及产品三后端和 COFF `Complete` 在产品批验收。候选探针可执行文件不属于发布产物。 [候选](candidates.json) · [原始日志](logs/probe-raw.zip) · [命令与原件摘要](logs/probe.json)

候选三份锁分别固定 26 / 22 / 18 项 registry 包。目标启用闭包由 `cargo metadata --locked --filter-platform` 及 `cargo tree --locked -e normal,build,features` 双记录。Rustls 启用了 ring 的默认特性，所以实际特性表带 `dev_urandom_fallback`。该标记在 ring 0.17.14 的实现源码中无消费点。Linux 从该确切版本进入已固定 `linux_disable_fallback` 的 getrandom 0.2.17。两个特性在产品锁合并后应按确切代码路径复核。ring 发布包带 `git.dirty=true`，源码身份以 Cargo registry 包 SHA-256 为准。其余源码身份、根证书生成文件、原文许可证和不使用的锁内目标项见供应链记录。 [首选 Cargo.lock](probe/selected/Cargo.lock) · [许可原文压缩包](probe/licenses.zip) · [锁及许可证复算入口](probe/supply.py)

`rustls 0.23.48` 对 ring 推荐 provider 入口给出其不含后量子算法的弃用提示。B7 的版本和组策略固定为已列出的 TLS 1.3 经典组。后续用依赖更新和独立审阅处理弃用。 [构建原件](logs/probe-raw.zip)

## 公告和风险

RustSec 数据库快照 `7a3b44c6877a878e00632e8177af5636e07403ee`，`cargo-audit 0.23.0` 分别对三份锁扫描，均无匹配公告或信息警告。crate 精确版本的 yanked 状态另读实际 sparse index 行。OpenSSL 官方公告 **CVE-2026-84782** 的受影响区间覆盖对照锁的 OpenSSL 3.6.3。因此排除该对照。OpenSSL 4.0.4 仅作为后续互操作用的独立隔离对端版本候选。 [扫描及复验入口](advisories.json) · [OpenSSL 官方公告](https://openssl-library.org/news/vulnerabilities/)

Cure53 2020 年报告覆盖当时的 rustls、ring、webpki 与周边库，无法据其签收当前锁和 Xiao 封装。候选残余风险包括 ring 本机代码、密码材料内部副本、目标系统熵和时钟、X.509 链和资源放大、根快照更新与撤销延迟。所有风险的接受权限在冻结契约 §九。 [版本与范围](candidates.json) · [Cure53 报告](https://github.com/rustls/rustls/blob/main/audit/TLS-01-report.pdf)

## 失败、复跑与使用方式

RustCrypto 初次三目标均遇 `Mac::new_from_slice` API 不匹配。改用 `KeyInit` 后 Windows/WSL 通过。macOS 初轮 ring 的交叉 C 编译误用了 Linux 头文件。RustCrypto 随后进入链接，但宿主 cc 缺 Darwin SDK。WSL 启动出错后改用 Windows 宿主。将临时目录转到 D 盘后，两组锁的 ARM64 Darwin 交叉检查通过。许可证收集首轮发现 RustCrypto 锁内 UEFI 专用 `r-efi` 未随包附带完整许可证，复跑保留该包原始许可声明及作者说明，其在三目标均未启用。RustSec 首轮部分 yanked 状态缺索引，复跑分别记录公告匹配和 sparse index 的 yanked 检查。 [逐次原件](logs/probe-raw.zip) · [摘要](logs/probe.json)

从仓库根运行复算。目标机器使用不同的新日志目录和独立 Cargo/target 路径。macOS 对象/链接尝试可从具有目标 SDK 的 Linux 主机复跑。

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b7/entry-20261204-b7-0/verify.py
python -B -X utf8 docs/DevDocs/assets/20o-b7/entry-20261204-b7-0/probe/run.py selected x86_64-pc-windows-msvc target/b7-replay/raw/windows/selected-1 --cargo-home target/b7-replay/cargo-selected --target-dir target/b7-replay/build
```

macOS 原生验证在 ARM64 Mac 上用同一探针入口，把 target 指定为 `aarch64-apple-darwin`。本机 ARM64 Mach-O 的对象头、C 对象和静态库摘要已入原件。三平台尚待独立安全审阅绑定正式产品产物。 [跨编译脚本](probe/macos-cross.sh) · [门禁结果](logs/verification.json)

开工闸门的 B6 前置由收口回执满足。D-12、D-15、20D、生成器与载体规则已对账，候选依赖在隔离 Cargo 缓存和目标目录探测。已有三平台维护矩阵，macOS 本批有交叉证据。20D 提案、中枢签收、产品证据及独立安全审阅分别以各自裁定为准。 [B7 开工闸门](../../../20o-b7-security-plan.md#二开工闸门) · [冻结摘要](freeze.sha256)

## 教程与向量

五份草案的源码和 stdout 在同一页面，矩阵记录逐字节 SHA-256、掩码、退出与下阶段执行入口。两种导入分别用入口基线的 Xiao 解析器检查，十个语法样本均过。正式产品运行逐字断言待 B7 后续。 [hash](tutorials/hash.md) · [HMAC](tutorials/hmac.md) · [CSPRNG](tutorials/csprng.md) · [AEAD](tutorials/aead.md) · [TLS](tutorials/tls.md) · [教程矩阵](tutorials.json) · [向量来源](vectors/sources.json)
