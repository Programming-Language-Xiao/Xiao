# 23C-TLS-CAP：显式能力与离线 TLS CLI 证据

本批不发布、不签收 23E，不改 Runtime/ABI/清单/registry/128× 限额。新增 CLI `--allow-crypto`，
只授予 `0x100`，与 environment 位独立；无选项仍省略能力字段，沿用核心 `0x7f`。
原生构建将授权经既有 options.capabilities 路径传给核心；VM/字节码/归档运行同理。
核心 validate_capability_mask 与 native metadata 已支持该位，无须改 Rust 产品代码。
重复/未知选项、test 等不支持入口、build -xar 携带授权均拒绝。

## 实际结果

| 平台/证据 | 状态 | 范围 |
| --- | --- | --- |
| [Windows TLS v4](windows-v4/summary.json) | success / complete=true | 正文逐字节断言；plain、FLA miss、FLA hit，各运行 3 场景，共 3 构建 / 9 运行 |
| [WSL TLS v4](linux-v4/summary.json) | success / complete=true | 同上；均真实 Bun CLI 与链接原生产物 |
| [Windows TLS v5](windows-v5/summary.json) | partial / complete=false | 同一源码 O0：plain/FLA/BCF 三场景 + close/drain 4 场景×2；SUB/三 pass 被 OBF-007 拒绝（7 构建/33 运行） |
| [WSL TLS v5](linux-v5/summary.json) | partial / complete=false | 同上 |
| [Windows 能力 v5](windows-capabilities-v5/summary.json) | success / complete=true | 代表性新增 pass `-bcf` 未授权原生 TLS 仍 X06-RUNTIME-026，保旧 EXE/无新 IR/无成功缓存 |
| [WSL 能力 v5](linux-capabilities-v5/summary.json) | success / complete=true | 同上 |
| [Windows TLS v6](windows-v6/summary.json) | success / complete=true | 同一源码 O0：plain/FLA/BCF/SUB/三 pass 各 3 场景 + close/drain 4 场景×2；9 构建 / 55 运行 |
| [WSL TLS v6](linux-v6/summary.json) | success / complete=true | 同上 |
| [Windows 能力 v6](windows-capabilities-v6/summary.json) | success / complete=true | 未授权 `-sub`、`-fla -bcf -sub` 原生 TLS 仍 X06-RUNTIME-026，保旧 EXE/无新 IR/无成功缓存（2 次 CLI） |
| [WSL 能力 v6](linux-capabilities-v6/summary.json) | success / complete=true | 同上 |
| [Windows TLS edge-v1](edge-v1/windows/summary.json) | success / complete=true | 新夹具 SHA；受信证书错误 DNS SAN、8 类 close/drain/取消×重复、3 组 4 并发、能力负例；5 构建 / 85 运行 |
| [WSL TLS edge-v1](edge-v1/linux/summary.json) | success / complete=true | 同上；Linux Runtime 归档 SHA 因 LLVM `.llvm.<number>` 内部名称后缀重建变化（成员级差异见 [runtime-member-diff.json](edge-v1/fixture-linux/runtime-member-diff.json)），HTTP 为新夹具 |
| [Windows 能力 v4](windows-capabilities-v4/summary.json) | success / complete=true | 12 次实际 CLI；source 四种授权、快捷运行、真实缓存 .xiaoc、归档、原生 TLS 未授权保护 |
| [WSL 能力 v4](linux-capabilities-v4/summary.json) | success / complete=true | 同上 |
| [Windows 示例命令](obfuscation-example-windows/summary.json) | success / complete=true | 2 条文档命令真实构建/运行；另验证显式无扩展名与默认名 |
| [Windows TLS v3（历史）](windows-v3/summary.json) | success / complete=true | 旧探针仅断言 200/长度；原证据保留 |
| [WSL TLS v3（历史）](linux-v3/summary.json) | success / complete=true | 同上 |
| [Windows 能力（历史）](windows-capabilities/summary.json) | success / complete=true | 原证据保留 |
| [WSL 能力（历史）](linux-capabilities/summary.json) | success / complete=true | 原证据保留 |
| [macOS arm64](macos-v1/README.md) | success / complete=true（run 49816531045） | 实际 CLI plain/FLA/BCF/SUB/三 pass 三场景 + close/drain 五变体，正文逐字节 `b"secure"`，能力负例；见 [macos/README.md](macos/README.md) |
| [macOS arm64 edge](macos-edge-v1/README.md) | success / complete=true（run 49851999298） | wrong.xiao.test 受信错误 SAN、8 类 close/drain + 3 组 4 并发压力、能力负例；旧 v1 证据保留 |

v4 TLS 成功：固定根/名称 `server.xiao.test`，TLS1.3 + ALPN http/1.1，回环对端响应
200 / `secure`（6 字节）；程序输出
`0\n0\n1\n1\n200\n6\n115\n101\n99\n117\n114\n101\n`，stderr 空，exit 0。探针从程序
stdout 末六行重建字节并断言精确等于 `b"secure"`（hex `736563757265`），同时核对对端
发送正文同为 `736563757265`；各成功记录含 `observed_response_body_hex`、
`expected_response_body_hex`、`peer_response_body_hex` 与 `response_body_exact=true`。
FLA 与 plain 的 stdout/stderr/exit 逐字一致，FLA 计数 >0（23 次变换），HTTP 组件/归档
摘要与 `23c-128x-64MiB-300s-1GiB-v1` 内嵌身份校验，缓存 miss→hit 且 EXE SHA 一致。
v3 探针仅断言状态与长度；`probe.py` 在 v4 已原地更新为逐字节断言，v3 旧探针源码快照保存为 [probe-v3.py](probe-v3.py)（取自 commit `426437f3`），v3 结果与生成源码未改写。

信任失败：临时自签 RSA 证书，SAN 名称匹配，证书有效期 2026-01-01 至 2028-01-01，
覆盖夹具固定墙钟；不加入信任根。预期 recoverable `HTTP_TLS_FAILED`、exit 3，
对端握手失败且未收到 HTTP 请求。plain/FLA/repeat 的诊断与退出逐字一致。
该错误是成功验证的预期拒绝，不能描述为 HTTPS 成功。

取消：对端确认已完成 TLS 握手并收到加密 HTTP 请求后写入原生受控取消文件，
通过现有 nonce 控制通道触发 `X09-DRIVER-001`、exit 2；plain/FLA/repeat 逐字一致。
各进程被回收、线程结束、对端观察 EOF。成功场景显式发送 close_notify。
未证明 Runtime 内部句柄/分配器计数归零，也未穷尽 close/drain 竞争；此前普通 HTTP
close/drain 证据仍保留在 [上批回执](../README.md)。

能力负例：无授权及仅 environment 的 crypto VM 请求仍 `X06-RUNTIME-026`；
`.xiaoc` 与 `.xar` 未授权拒绝、授权运行。原生 TLS plain/FLA 未授权构建均
`X06-RUNTIME-026`，旧 EXE 保持、无新 IR/成功缓存；详见各 capabilities 摘要。
该构建拒绝与运行时证书拒绝属于不同阶段。

## 示例页 Windows 命令修正与实测

`docs/UseDocs/tooling/cli/obfuscation-example.md` 已改为 Windows 显式
`-o plain.exe`/`-o obfuscated.exe`，并说明 `-o` 按给定路径原样使用、仅省略 `-o` 的默认名
在 Windows 追加 `.exe`；`docs/UseDocs/tooling/cli/build.md` 同步澄清。
[obfuscation-example-windows/summary.json](obfuscation-example-windows/summary.json) 在隔离目录
用候选 core/manifest 实际构建并运行（源码与 `obfuscation-example.xiao` 逐字节一致）：

- `doc-plain`：文档 Windows 命令，构建 exit 0，`plain.exe` 存在；运行 stdout `1\n`
  （hex `310a`）、stderr 空、exit 0。
- `doc-obfuscated`：文档 Windows 三 pass 命令，构建 exit 0，`obfuscated.exe` 存在；运行结果同上。
- `explicit-noext`：`-o plain-noext` 产出无扩展名的 `plain-noext`，`plain-noext.exe` 不存在。
- `default-omitted`：省略 `-o` 产出 `build/obfuscation-example.exe`，无扩展名裸名不存在。

原始构建/运行 stdout/stderr、exit、输出存在性与产物 SHA 见该目录；
[probe-example.py](probe-example.py) 与 [Windows 示例摘要](obfuscation-example-windows/summary.json) 可复现；完整复现命令见 [windows-v4-commands.txt](windows-v4-commands.txt)（本地 `.cmd` 包装因仓库 `.gitignore` 的 `*.cmd` 规则未入库）。
初次本机尝试在构建前因 Git Bash PATH/工具链环境失败，原始记录保留在
`obfuscation-example-windows-initial-gitbash-path/` 与
`obfuscation-example-windows-initial-link-probe/`；最终结果在干净 Windows PATH + VsDevCmd
下取得，不是产品拒绝。

## 材料与复现

沿用独立 B8 `b8-evidence` / Runtime `tls-test-support` 归档，无重新构建、无源码或
生产根修改。构建命令与拆分符号证据见 [原夹具调查](../investigation.md) 以及
`../windows-fixture/`、`../linux-fixture/`。core/runtime/http/manifest/CA/叶证书 SHA
全部保存在各平台 TLS summary.materials 中；Windows Runtime SHA 为
`4c9e131d28e99b0145936381257a99653ad3a8547a2dd24aae7364f9e9e31cb7`，HTTP SHA 为
`92e772f1f5c90a7b927dc241b5002bb199d3f2bd2c78d55ee4ee67557f70369a`。
v4 沿用同一材料摘要且未重建夹具；`https.xiao` 改为打印响应正文字节
（Windows 收据 `8827b404c4c70359a683d628ddd60115808cad0069fc8a134d034c9a26c52399`，
WSL LF 收据 `8c8667f7d17b2c443ae23e96a350e70262f5860e5756083afd7609efaff69d05`），
v3 结果与生成的 `https.xiao` 保留原字节；旧 v3 探针源码见 [probe-v3.py](probe-v3.py)。

[probe.py](probe.py) 使用实际 CLI argv、独立工作目录/缓存/XIAO_HOME；`--sources https`
仅运行本批 TLS 集合。参数 `--repo --core --runtime --sdk --manifest --work --receipt`
均为显式路径；runtime 同目录 `http/` 下须有相应 HTTP 归档。SDK 工具取自固定清单。
[probe-capabilities.py](probe-capabilities.py) 运行能力正负例；v4 结果另见
`windows-capabilities-v4/`、`linux-capabilities-v4/`。逐次响应 JSON、构建/运行
stdout/stderr、exit、内嵌身份与 SHA 位于上表目录；[verify-v4.py](verify-v4.py) 独立复核
缓存、身份、正文逐字节与能力断言并写入 [checks/v4-verification.json](checks/v4-verification.json)。
Windows 复现命令记录在 [windows-v4-commands.txt](windows-v4-commands.txt)（含 Git `usr\bin` 的 OpenSSL 路径；本地 `.cmd` 包装因 `*.cmd` 忽略未入库）；[windows-v4-command.log](windows-v4-command.log) 仅为执行包装的原始输出（VsDevCmd 横幅与 `vswhere.exe` 警告），不含命令本身。所有网络连接只在本机回环。
夹具通过宿主内部测试变量安装固定根和时间，不依赖给 Xiao 程序 environment 能力。
私钥仅在临时工作目录，未复制进本批证据。

## 初跑发现，原始证据不改写

[windows/summary.json](windows/summary.json) 与 [linux/summary.json](linux/summary.json)
保留初跑 incomplete：Python TLS 对端未发送 close_notify，握手及请求成功后 Runtime
按 HTTP_TLS_FAILED 关闭。修复测试对端后 Windows 第二次
[windows-v2/summary.json](windows-v2/summary.json) 的成功场景通过，但数字 IP URL
在连接前即 HTTP_INVALID_INPUT，并非名称不匹配。两次均为探针假设错误，不伪造为产品成功。
最终集合用有效期覆盖固定时间的自签证书验证真实信任失败。
独立的“受信证书但错误 DNS SAN”在 v4 初跑时仍 not_run：现有 fixture 仅映射固定名称，且未提供签发 CA 私钥；
本批未改 DNS/产品或关闭校验。未来可另备隔离签发材料，保持生产根不变。
（后续 Windows/WSL edge-v1 与 macOS edge 真机已用仅 `b8-evidence` 生效的 `XIAO_B8_TEST_TLS_HOST` 测试别名补证受信错误 SAN；本段保留 v4 初跑时的历史状态。）
本次 v4 初次命令行尝试因干净 PATH 缺少 `openssl` 在生成临时证书前退出，环境日志保留为
`windows-v4-command-initial.log`；补齐 Git `usr\bin` 后重跑，未计入产品结果。

## macOS 设计与边界

CLI 无平台分支。后续 CI 应先构建同源码/features 的独立 fixture Runtime/HTTP 归档并
保存 SHA 与符号拆分记录，再在独立目录按上表运行两个探针；使用固定 SDK/macOS 清单、
core 与 fixture archive 路径，不改生产清单。Python ssl 需要 TLS1.3 和 OpenSSL CLI；
服务端使用固定 DER 证书与 PKCS8，发送 close_notify，测试变量仅传入 fixture EXE。
保留能力正负例、信任失败、取消、EXE/身份/cache 原始证据。设计时尚无真机证据，后续已由 macOS arm64 v1（run `49816531045`）与 edge（run `49851999298`）真机补上，结果分别导入 [macos-v1/README.md](macos-v1/README.md) 与 [macos-edge-v1/README.md](macos-edge-v1/README.md)。

v4 只覆盖 O0 FLA；v5 已补 `-bcf` 的 TLS 场景与 TLS close/drain 差分，但 `-sub` /
`-fla -bcf -sub` 构建被产品 OBF-007 预算节流拒绝（见 v5 段）；受信错误名称、内部资源归零、
更广 close/drain 竞争、macOS 当时仍待后续补证（后续 v6、edge-v1、macOS v1/edge 已补其中多项；
混淆内部资源归零仍 not_run）；不据此声称 TLS 全范围或 R4 关闭。
门禁原始日志与初次失败见 [checks](checks/README.md)，后续修正检查单独保存，不覆盖失败。


## 最终检查与清理

两平台 parser/index 专项各30项通过，typecheck、Rust相关45项、Python语法与三个文档门禁通过。
CLI全集仍有未解决失败：Windows Git冷启动1项；WSL main/REPL多行相关9项，详见检查回执。
临时缓存与本批生成私钥已清理，保留EXE/字节码/归档摘要与原始证据；清理记录见
`cleanup-windows.json`、`cleanup-linux.json`。Windows初次清理遇到只读缓存文件，
范围校验后仅对本批缓存解除只读重试；未清理共享SDK、core或fixture归档。

23C-C2 v4 复查：typecheck、Windows/WSL parser/index 专项各 30 项、`cargo fmt --check`、
Python 语法与 docs/usedocs/layout 门禁均通过，`verify-v4.py` 独立断言通过；原始日志见
[checks 的 v4 段](checks/README.md)。v4 临时缓存与私钥已清理，记录见
`cleanup-windows-v4.json`、`cleanup-linux-v4.json`；未复制私钥入证据，v3 证据与旧清理记录未改写。
本批未 commit/push，未修改产品 Rust/TS、Runtime/ABI、协议、默认权限、清单/registry/限额或根 README 来源披露。

## 23C-TLS-PASSES v5 补证（2026-12-16）

[v5 探针](probe-v5.py) 在 Windows/WSL 实际 CLI 上扩展 O0 多 pass 与 TLS close/drain。沿用 v4 同一
源码（[Windows](windows-v5/https.xiao) / [WSL](linux-v5/https.xiao) 与 v4 逐字节相同）、同一固定核心、
fixture Runtime/HTTP 归档与证书；材料 SHA 与 v4 完全一致，未重建夹具。每平台 7 次构建、33 条运行记录；
由于 `-sub` 与 `-fla -bcf -sub` 被产品拒绝，两平台摘要均为 `complete=false`、`execution_complete=true`，
**不得当作多 pass TLS 全部通过**。

| 变体（O0，`--obf-seed 1`） | 构建 / 缓存 | 内嵌身份 pass 计数 | TLS 三场景 |
| --- | --- | --- | --- |
| plain | success；cache n/a | n/a | 成功/不受信/取消通过 |
| `-fla` | miss→hit；重复 EXE SHA 相同 | FLA 23 次（23/24 函数 changed） | 与 plain 逐字一致 |
| `-bcf` | miss→hit；重复 EXE SHA 相同 | BCF 576 次（23/24 函数 changed） | 与 plain 逐字一致 |
| `-sub` | blocked：exit 2 `X11-CLI-OBF-007` / `pass-budget-throttled` | 无成功身份 | 未运行 |
| `-fla -bcf -sub` | blocked：同上 | 无成功身份 | 未运行 |

成功混淆构建逐项断言：内嵌 `budget_policy` 为 `23c-128x-64MiB-300s-1GiB-v1`，config passes/seed 正确，
`runtime_link_inputs.components` 含 `http`，归档摘要含 fixture HTTP 与 Runtime 的真实 SHA；首次
`cache_hit=false`、重复构建 `cache_hit=true` 且重复 EXE SHA 与主构建及内嵌身份一致。三场景沿用 v4
逐字节断言：成功 stdout 为 `0\n0\n1\n1\n200\n6\n115\n101\n99\n117\n114\n101\n`（37 字节），末 6 行重建
正文精确等于 `b"secure"`（hex `736563757265`）、stderr 空、exit 0；不受信证书 `HTTP_TLS_FAILED`/exit 3、
stdout 仅控制前缀、对端握手失败且无 HTTP 请求；受控取消 `X09-DRIVER-001`/exit 2、对端收到加密请求并
观察 EOF、进程回收。plain/FLA/BCF 的 stdout/stderr/exit 逐字一致。成功及完成握手的场景均协商
TLSv1.3 与 ALPN `http/1.1`（不受信证书握手失败）。

### `-sub` / 三 pass 的实际阻塞（不是成功）

在两平台，`https-sub` 与 `https-fla-bcf-sub` 构建均返回 exit 2、`X11-CLI-OBF-007`、
`phase=pass-budget-throttled`；旧 EXE 保持、无新 IR、无成功缓存（见 summary 的 `blocked_variants`），
没有生成可运行 EXE 或内嵌身份，因此没有伪造其 TLS 场景、pass 计数或缓存结果。独立诊断
（[Windows](windows-v5/sub-budget-diagnostic.json)、[WSL](linux-v5/sub-budget-diagnostic.json)；
[diagnose-sub.py](diagnose-sub.py) 用同候选插件与 128× 预算对 plain CLI IR 隔离 `@main` 后手工 opt，
仅用于定位，**不是产品 CLI 成功**）显示：24 个函数中唯一 `budget_limited=true` 的是 3 指令生成启动
包装 `xiao_application_main`（`eligible_sites=0`，`transformations=0`）；`xiao_entry` 有 2 个 SUB
候选并实际变换 2 次。插件 SUB 自动预算上限至少 64，而该 3 指令函数在 IR 预算下限 256 下可用预算
小于 768，因此必然置位 `budget_limited`；产品 `changed_report` 对所有函数的 `budget_limited` 失败关闭，
故任何带 HTTP 动态入口的候选经 CLI `-sub` 或含 SUB 组合都会被拒绝。本批不改产品/插件/预算，也不以
非 TLS 或手工 opt 结果替代 TLS 成功证据；该限制留待后续批次处理。

### TLS close/drain 差分

对 plain、FLA、BCF（三 pass 被拒未运行）每平台每场景重复 2 次，共 3 变体×2 = 6 次/场景；每次进程回收、
对端线程结束、无 15 s 超时，三变体 stdout/stderr/exit 逐字一致、重复间稳定：

| 场景 | 对端行为 | 一致观察 |
| --- | --- | --- |
| `tls-abrupt-after-response` | 完整 200/`secure` 响应后不发 close_notify 直接 TCP close | exit 3 / `HTTP_TLS_FAILED`；stdout 控制前缀；对端见请求与响应、`abrupt_close=true`、`close_notify_sent=false` |
| `tls-truncated-before-response` | 握手并收到加密请求后直接 close，无响应/无 close_notify | exit 3 / `HTTP_TLS_FAILED`；stdout 控制前缀；对端 `closed_without_response=true`、`abrupt_close=true` |
| `tls-close-notify-before-response` | 握手并收到加密请求后正常 close_notify，无响应 | exit 3 / `HTTP_PROTOCOL`；stdout 控制前缀；对端 `close_notify_sent=true`、`response_sent=false` |
| `tls-fragmented-drain` | 4 个 TLS 记录各间隔 0.05 s 发送完整响应后正常 close_notify | exit 0、stderr 空、正文逐字节 `b"secure"`；对端 `fragments=4`、`close_notify_sent=true`、`eof=true` |

观察与 B8 冻结语义一致：结果未交付前 TLS 截断为 `HTTP_TLS_FAILED`，响应前干净关闭通知为
`HTTP_PROTOCOL`，完整响应+关闭通知成功。每场景单次耗时见 summary 的 `seconds`（均远低于超时上限）。

### 能力负例与检查

代表性新增 pass 未授权构建：[Windows](windows-capabilities-v5/summary.json) /
[WSL](linux-capabilities-v5/summary.json) 各 1 次实际 CLI（`-bcf --obf-seed 1`，无 `--allow-crypto`）仍
exit 2 `X06-RUNTIME-026`，旧 EXE 保持、无新 IR、无成功缓存；v4 的 12 次能力矩阵原样保留。

复现命令见 [windows-v5-commands.txt](windows-v5-commands.txt) 与
[linux-v5-commands.txt](linux-v5-commands.txt)（均为已入库文本，不链接被 `.gitignore` 忽略的 `.cmd`）。
[verify-v5.py](verify-v5.py) 独立断言缓存/身份/正文/close-drain/能力并写出
[checks/v5-verification.json](checks/v5-verification.json)。临时缓存与私钥已清理，保留 EXE 与原始摘要，
见 [cleanup-windows-v5.json](cleanup-windows-v5.json)、[cleanup-linux-v5.json](cleanup-linux-v5.json)；
v3/v4 证据与旧探针源码未改写。

未覆盖：`-sub` 与 `-fla -bcf -sub` 的 TLS 成功场景/pass 计数/缓存/身份（上述产品阻塞）；
三 pass 的 close/drain；macOS TLS；受信证书错误 SAN；混淆内部资源计数归零；更广 TLS close/drain
并发或压力矩阵；其它 pass 组合（含可选 `-O1 -fla`）；完整 CLI 全集未重跑（旧 Windows 1 / WSL 9
失败记录保留）。

## 23C-SUB-BUDGET / 23C-TLS-PASSES v6 补证（2026-12-16）

v5 阻塞的根因是插件在预算小且函数没有可变换候选时也置位 `budget_limited`：TLS 程序中 24 个函数里
仅生成启动包装 `xiao_application_main` 出现 `eligible=false, eligible_sites=0, transformations=0,
observation_reason=no_eligible_sites, budget_limited=true`，`xiao_entry` 有 2 个 SUB 候选并实际变换 2 次；
产品 `changed_report` 原先对任何 `budget_limited=true` 失败关闭（`X11-CLI-OBF-007`/`pass-budget-throttled`）。
修复仅改 `core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs::changed_report`：

- 仅当严格同时满足 `status=ran`、`eligible=false`、`eligible_sites=0`、`transformations=0`、
  `observation_reason=no_eligible_sites`、`budget_limited=true` 时接受该零候选观测，且不计入
  changed/transformations；有候选/变换、其它原因或非 `ran` 组合仍 `X11-CLI-OBF-007` 拒绝，`budget_limited` 非布尔按
  `X11-CLI-OBF-008`/inconsistent-transformation-record 拒绝；完全缺失该键时走既有 `ran` 分支（按未限流处理；冻结观测
  插件始终输出布尔字段），其它必填字段缺失/类型不符或不一致仍失败关闭。
- 修复预算误拒后三 pass 暴露另一处结构性跳过：BCF 块膨胀后 `xiao_entry` 的 flattening 记录
  `status=skipped, skip_reason=too many blocks`（初跑证据 [linux-v6-initial-unsupported-skip](linux-v6-initial-unsupported-skip/summary.json)）；
  产品原仅接受冻结的 `too few blocks`。现仅对 flattening 同时接受两个冻结结构原因 `too few blocks` /
  `too many blocks`，仍不计入 changed/transformations，且该 pass 仍必须至少有一个实际变换函数；其它
  pass 或其它跳过原因继续 `X11-CLI-OBF-008`/unsupported-skip 失败关闭。

未改插件源码/观测 patch/工具清单/SDK/128× 策略或任何 Runtime/ABI/协议/registry；生产 manifest SHA 不变
（Windows `44eacb3e...` / Linux `d7180166...`）。新增/扩展单元测试覆盖零候选接受、候选/变换/布尔/原因/
缺失/类型拒绝矩阵、flattening 两个结构跳过及仅跳过零变化拒绝，既有真实限流/128×/上游 budget skip
测试保留；`xiao-codegen-llvm --lib` 102 passed / 3 ignored。

### 重建与材料身份

在隔离 target 用相同命令/profile（`CARGO_PROFILE_DEV_OPT_LEVEL=1`，`-p xiao-driver --bin xiao-core`，
features 不变）重建产品 core：Windows `9f14daf1...`（23000064 字节）、WSL `764ff165...`（97365584 字节），
均不同于 v5 核心；构建日志见 [Windows initial](checks/core-build-windows-v6-initial.log)、
[Windows fix](checks/core-build-windows-v6-fix.log)、[WSL initial](checks/core-build-linux-v6-initial.log)、
[WSL fix](checks/core-build-linux-v6-fix.log)。夹具 Runtime/HTTP 归档未重建，features 仍为
`b8-evidence` / `core_features tls-test-support` 且 SHA 与 v5 相同（Windows Runtime `4c9e131d...` / HTTP
`92e772f1...`；WSL Runtime `1ea926fa...` / HTTP `80f9d240...`）；完整记录见 [v6-core-build.json](v6-core-build.json)。

### 实际 CLI 结果

两平台各 9 次实际 CLI 构建（plain 1 次 + 4 个混淆变体各首次/重复）、55 条运行记录；固定源码与
`https.xiao` 逐字节同 v4/v5（源码 SHA 未变），O0、`--obf-seed 1`、`--allow-crypto`，隔离工作目录/缓存。
全部构建 `complete=true`，无 `blocked_variants`。

| 变体（O0，`--obf-seed 1`） | 构建 / 缓存 | 内嵌身份 pass 变换（changed 函数数） | TLS 三场景与 close/drain |
| --- | --- | --- | --- |
| plain | success；cache n/a | n/a | 成功/不受信/取消与 close/drain 通过 |
| `-fla` | miss→hit；重复 EXE SHA 相同 | FLA 23（23） | 与 plain 逐字一致 |
| `-bcf` | miss→hit；重复 EXE SHA 相同 | BCF 576（23） | 与 plain 逐字一致 |
| `-sub` | miss→hit；重复 EXE SHA 相同 | SUB 2（1）；零候选 SUB 23（含 `xiao_application_main`） | 与 plain 逐字一致 |
| `-fla -bcf -sub` | miss→hit；重复 EXE SHA 相同 | SUB 2（1）、BCF 576（23）、FLA 22（22）；零候选 SUB 23/BCF 1/FLA 0；`xiao_entry` flattening 为 `too many blocks` 结构跳过 | 与 plain 逐字一致 |

成功混淆构建逐项断言：内嵌 `budget_policy` 为 `23c-128x-64MiB-300s-1GiB-v1`，config passes/seed 正确，
`runtime_link_inputs.components` 含 `http`，归档摘要含 fixture HTTP 与 Runtime 真实 SHA；首次
`cache_hit=false`、重复 `cache_hit=true` 且重复 EXE SHA 与主构建及内嵌身份一致；零候选记录计数由内嵌报告逐函数重算
（`eligible=false, transformations=0, changed=false, reason=no_eligible_sites`）并与摘要一致，未计入
changed/transformations。内嵌身份报告不保留插件 `budget_limited` 原字段；零候选接受由 v5 诊断、产品判定修复与 v6
构建成功共同支持（若仍误拒则无法产出这些 EXE）。三场景沿用 v4/v5 逐字节断言：成功 stdout 为
`0\n0\n1\n1\n200\n6\n115\n101\n99\n117\n114\n101\n`（37 字节），末 6 行正文精确等于 `b"secure"`
（hex `736563757265`）、stderr 空、exit 0；不受信证书 `HTTP_TLS_FAILED`/exit 3、stdout 仅控制前缀、
对端握手失败且无 HTTP 请求；受控取消 `X09-DRIVER-001`/exit 2、对端收到加密请求并观察 EOF、进程回收；
五变体 stdout/stderr/exit 逐字一致。

### TLS close/drain 差分（含三 pass）

五变体每场景重复 2 次，共 5 变体×4 场景×2 = 40 次 close/drain 运行（加上三场景共 55 条运行）；每次
进程回收、对端线程结束、无 15 s 超时，五变体 stdout/stderr/exit 逐字一致、重复间稳定：

| 场景 | 对端行为 | 五变体一致观察 |
| --- | --- | --- |
| `tls-abrupt-after-response` | 完整 200/`secure` 响应后不发 close_notify 直接 TCP close | exit 3 / `HTTP_TLS_FAILED`；stdout 控制前缀；对端见请求与响应、`abrupt_close=true`、`close_notify_sent=false` |
| `tls-truncated-before-response` | 握手并收到加密请求后直接 close，无响应/无 close_notify | exit 3 / `HTTP_TLS_FAILED`；stdout 控制前缀；对端 `closed_without_response=true`、`abrupt_close=true` |
| `tls-close-notify-before-response` | 握手并收到加密请求后正常 close_notify，无响应 | exit 3 / `HTTP_PROTOCOL`；stdout 控制前缀；对端 `close_notify_sent=true`、`response_sent=false` |
| `tls-fragmented-drain` | 4 个 TLS 记录各间隔 0.05 s 发送完整响应后正常 close_notify | exit 0、stderr 空、正文逐字节 `b"secure"`；对端 `fragments=4`、`close_notify_sent=true`、`eof=true` |

观察与 B8 冻结语义一致；成功及完成握手的场景均协商 TLSv1.3 与 ALPN `http/1.1`。单次耗时见各
summary 与 `seconds`（均远低于超时上限）。

### 能力负例与初跑说明

未授权 `-sub` 与 `-fla -bcf -sub` 原生 TLS 构建：[Windows](windows-capabilities-v6/summary.json) /
[WSL](linux-capabilities-v6/summary.json) 各 2 次实际 CLI（无 `--allow-crypto`）仍 exit 2
`X06-RUNTIME-026`，旧 EXE 保持、无新 IR、无成功缓存；v5 的 `-bcf` 负例与 v4 能力矩阵原样保留。

初跑时的探针缺陷与中间证据分别保留：[linux-v6-initial-probe-error](linux-v6-initial-probe-error/summary.json)
（探针读取 flattening skipped 记录时误用 `reason` 键触发 KeyError，产品构建本身已成功，修复为 `.get('reason')`）、
[linux-v6-initial-unsupported-skip](linux-v6-initial-unsupported-skip/summary.json)（三 pass 暴露
`too many blocks` 结构跳过）、[windows-v6-initial-stopped](windows-v6-initial-stopped/summary.json)
（接受 `too many blocks` 前的旧核心首次 Windows v6 试跑，主动中止）和
[linux-capabilities-v6-initial-core](linux-capabilities-v6-initial-core/summary.json)
（旧核心能力证据，SHA 已被最终核心取代）；均不作为最终成功证据。

复现命令见 [windows-v6-commands.txt](windows-v6-commands.txt) 与
[linux-v6-commands.txt](linux-v6-commands.txt)（已入库文本，不链接被 `.gitignore` 忽略的 `.cmd`）。
[verify-v6.py](verify-v6.py) 独立断言缓存/身份/正文/零候选/结构跳过/close-drain/能力并写出
[checks/v6-verification.json](checks/v6-verification.json)。临时缓存与私钥已清理，保留 EXE 与原始摘要，
见 [cleanup-windows-v6.json](cleanup-windows-v6.json)、[cleanup-linux-v6.json](cleanup-linux-v6.json)；
v3/v4/v5 证据与旧探针源码未改写。

未覆盖（v6 批次）：受信证书错误 SAN；混淆内部资源计数归零；更广 TLS close/drain 并发或压力矩阵；其它 pass
组合（含可选 `-O1 -fla`）；macOS TLS；完整 CLI 全集未重跑（旧 Windows 1 / WSL 9 失败记录保留）。
后续 edge-v1 与 macOS 真机证据见本页后文；混淆内部资源计数归零仍 not_run。
v5 的 `-sub`/三 pass 阻塞记录仅作为历史失败证据保留，已由本段 v6 实际 CLI 成功证据补上。

## macOS arm64 TLS 工作流（真机证据：run 49816531045）

独立轻量工作流 [ollvm-macos-tls.yml](../../../../../../../.github/workflows/ollvm-macos-tls.yml)
与 macOS 探针/独立复核/收尾脚本，设计、复现命令、artifact 字段、导入步骤与风险见
[macos/README.md](macos/README.md)。**macOS arm64 真机 run `49816531045`（HEAD `f1f12f58`）success**：
实际 CLI plain/FLA/BCF/SUB/三 pass 三场景 + 四类 close/drain 五变体（正文逐字节 `b"secure"`、
不受信 `HTTP_TLS_FAILED`/3、取消 `X09-DRIVER-001`/2、缓存/身份/能力负例）通过，证据导入
[macos-v1/README.md](macos-v1/README.md) 并经 `verify-macos-tls.py` 本地复核。首跑 `49813568378`
仅因工作流 prepare 同步骤引用 `GITHUB_ENV` 报 unbound variable 失败（prepare 成功），修正为
`f1f12f58` 后成功；v1 本身受信错误 SAN、内部资源归零、更广并发、可选 O1/其它 pass 与发布签收未测；
其中受信错误 SAN、8 类 close-drain 与 3 组 4 并发已由后续 edge 真机 run `49851999298` 补证（见下节与
[macos-edge-v1/README.md](macos-edge-v1/README.md)），内部资源归零、可选 O1/其它 pass 与发布签收仍未测。
未改生产 Runtime/ABI/协议/清单/默认权限/registry/128× 策略或根 README。

## 23C-TLS-EDGE：受信证书错误 SAN、close/drain 并发/压力与内部资源复查（2026-12-16）

本批仅改 `core/rust/crates/xiao-runtime-http/src/http/fixture.rs`（仅 `#[cfg(feature="b8-evidence")]` 测试构建）：
在已有 `XIAO_B8_TEST_LOOPBACK_TLS=1` 生效时，读取可选环境变量 `XIAO_B8_TEST_TLS_HOST` 把一个额外
测试主机名别名映射到回环，并沿用同一隔离测试根/固定墙钟；默认名称 `server.xiao.test`、证书 SAN、
标准 WebPKI 校验、生产根、生产构建（无 feature 时该模块不编译）、ABI/协议/工具清单/默认权限/
registry/128× 策略与根 README 均未改。差异仅此测试文件，见
[fixture-source.diff](edge-v1/fixture-windows/fixture-source.diff) 与
[fixture-build.json](edge-v1/fixture-build.json)。Windows 探针须在 Visual Studio Developer
Command Prompt 环境运行（clang 链接探测与 `cargo test` 需要 VS 环境），复现命令见
[windows-edge-commands.txt](windows-edge-commands.txt)、[linux-edge-commands.txt](linux-edge-commands.txt)
（已入库文本，不链接被忽略的 `.cmd`）。

### 隔离夹具重建

两平台使用与旧夹具相同的 features/target（`xiao-runtime-http/b8-evidence`、`xiao-runtime/tls-test-support`）
重建 Runtime/HTTP 归档；`archives.json`、Cargo 日志分别保存于
[fixture-windows](edge-v1/fixture-windows/archives.json) / [fixture-linux](edge-v1/fixture-linux/archives.json)，
19 个 HTTP ABI 归属、成员数、共享成员与 allocator 拆分校验均通过：

| 平台 | Runtime 归档 SHA（旧 → 新） | HTTP 归档 SHA（旧 → 新） |
| --- | --- | --- |
| Windows | `4c9e131d…31cb7` → `4c9e131d…31cb7`（字节相同） | `92e772f1…70369a` → `d99dde68…1b05b` |
| WSL | `1ea926fa…cbabc9` → `fd0b8272…41416d` | `80f9d240…1519e` → `314308c7…f86a1` |

Windows Runtime 归档与旧夹具逐字节相同；WSL Runtime 归档重建 SHA 变化，但相对本批唯一源码差异
在 `xiao-runtime-http` 的 fixture.rs。旧/新 WSL Runtime 归档仍在宿主可提取，成员级对比证据已归档
[fixture-linux/runtime-member-diff.json](edge-v1/fixture-linux/runtime-member-diff.json)：651 个成员中
643 个字节相同且成员名相同，8 个 `xiao_runtime` CGU 成员仅内部名称的 LLVM 后缀变化
（`.llvm.5288726121899432068` → `.llvm.10242253568712373375`，53 个符号名 + 48 个节名），归一后非名称节
内容与 `.symtab` 大小一致；未观察到代码/只读数据节内容差异，属名称/序号级重建差异而非源码修改证据，不
代替语义重链。HTTP 归档按预期包含别名扩展而变化。
核心仍复用 v6 同 HEAD 隔离构建的 `xiao-core`（Windows `9f14daf1…` / WSL `764ff165…`），未重建核心、
未改生产清单（Windows `44eacb3e…` / Linux `d7180166…`）。

### 实际 CLI 结果

两平台各 5 次实际 Bun CLI 构建（plain 1 次，`-fla`、`-fla -bcf -sub` 各首次 miss 与重复 hit）与 85 条运行记录；
[Windows](edge-v1/windows/summary.json) / [WSL](edge-v1/linux/summary.json) 均为 `execution_complete=true`、
`complete=true`、`capabilities_complete=true`、`blocked_variants=[]`。真实 O0 `--obf-seed 1 --allow-crypto` 构建身份：
FLA 23 次变换；三 pass SUB 2 / BCF 576 / FLA 22 次变换，零候选记录 SUB 23 / BCF 1 / FLA 0（含
`xiao_application_main`），flattening `too many blocks` 结构跳过；内嵌 `budget_policy`、核心 SHA、组件
`http` 与本次新夹具 Runtime/HTTP 归档 SHA 全部匹配，重复构建命中缓存且 EXE SHA 与内嵌身份一致。
未授权 `plain` 与 `-fla -bcf -sub` 原生 TLS 构建仍 exit 2 `X06-RUNTIME-026`，旧 EXE 保持、无新 IR、
无成功缓存（每平台 2 次 CLI，记录在各 summary 的 `capabilities`）。

**受信证书错误 DNS SAN**：对端使用固定隔离根签发的 `server.der` 叶证书（SAN `server.xiao.test`）
与固定墙钟，客户端 URL/SNI 使用 `wrong.xiao.test`，由 `XIAO_B8_TEST_TLS_HOST=wrong.xiao.test` 仅在
`b8-evidence` 夹具中映射回环；证书链/有效期本身有效，只有 WebPKI 名称不匹配。三变体（plain、FLA、
三 pass）结果逐字一致：exit 3、`code=HTTP_TLS_FAILED`、stdout 仅控制前缀 `0\n0\n1\n1\n`、stderr 为脱敏
TLS 失败诊断（span 377..441）；对端握手失败且未收到任何 HTTP 请求（`trusted_leaf_used=true`、
`certificate_dns_mismatch=true`、`requested_host=wrong.xiao.test`、无 `request_hex`）。
对照 `tls-untrusted`（同名为匹配 SAN 的临时自签证书、未加入信任根）同样是 exit 3 / `HTTP_TLS_FAILED`、
对端握手失败且无请求；两者**公开 Runtime 诊断与退出逐字相同**（`public_diagnostic_identical=true`、
Python 对端均报握手期 EOF），Runtime 不暴露底层 rustls 错误类别，因此不能声称存在不同的错误码；
二者区别由测试材料与场景保证：受信夹具叶证书仅名称不匹配 vs 未受信自签链。控制场景 `tls-success`
同证书/根/墙钟在 `server.xiao.test` 下成功（exit 0，正文逐字节 `b"secure"`/hex `736563757265`，
TLS1.3 + ALPN `http/1.1`）。

**close/drain 与新增时序**（每场景 plain/FLA/三 pass 各 3/2/3 次重复，共 8 次顺序运行；加 3 组并发 4 次，
涉及并发的 3 场景各 12 次；每次进程回收、对端线程结束、无挂起/超时，`seconds` 最大约 0.33 s）：

| 场景 | 对端行为 | 两平台各变体记录一致观察 |
| --- | --- | --- |
| `tls-abrupt-after-response` | 完整响应后无 close_notify 直接 TCP close | exit 3 / `HTTP_TLS_FAILED` |
| `tls-truncated-before-response` | 握手并收到请求后直接 close，无响应/无 close_notify | exit 3 / `HTTP_TLS_FAILED` |
| `tls-close-notify-before-response` | 收到请求后正常 close_notify，无响应 | exit 3 / `HTTP_PROTOCOL` |
| `tls-fragmented-drain` | 4 个 TLS 记录间隔 0.05 s 发送完整响应后 close_notify | exit 0、stderr 空、正文 `b"secure"` |
| `tls-handshake-early-close` | accept 后读取 ClientHello 字节即关闭，不回 ServerHello | 记录实际码 exit 3 / `HTTP_TLS_FAILED`；无 HTTP 请求 |
| `tls-partial-record-close` | 握手+收到请求后仅发送首条加密 TLS record 前半（42/85 字节）即 shutdown/close | 记录实际码 exit 3 / `HTTP_TLS_FAILED`；record 截断、无 close_notify |
| `tls-slow-fragmented-cancel` | 发首片后写原生取消文件，再慢速分片（0.1 s/片） | exit 2 / `X09-DRIVER-001`；对端在取消前发 1 片，后续写出现 BrokenPipe/SSLEOF，EOF |
| `tls-half-close-after-response` | 完整响应后 TCP 写半关闭，无 TLS close_notify | 记录实际码 exit 3 / `HTTP_TLS_FAILED`；对端收到完整响应 |

新时序中 `tls-handshake-early-close`、`tls-partial-record-close`、`tls-half-close-after-response` 在探针中标记
`differential_only=true`（不硬编码预期，按 plain/混淆逐字差分与重复稳定校验，记录的实际码如上且两平台一致）；
`tls-slow-fragmented-cancel` 使用既有根取消语义预期 `X09-DRIVER-001`/exit 2，前四个沿用既有 close/drain
冻结语义预期。`tls-fragmented-drain` 的合法成功正文逐字节 `b"secure"` 断言继续保留。探针初版在
`tls-partial-record-close` 发送半条 record 后等待客户端关闭而未立即关闭写端，曾得到 `HTTP_TIMEOUT`；
修正为先 `shutdown(SHUT_WR)` 再关闭后重跑两平台完整证据，最终记录为 exit 3 / `HTTP_TLS_FAILED`（不是
产品 timeout/flaky，该中间结果未保留为最终证据）。**并发**：
`concurrent-fragmented-drain`、`concurrent-slow-cancel`、`concurrent-abrupt-close` 三组各由 4 个独立进程/回环连接
（plain、FLA、三 pass、plain）经 barrier 同时启动，全部进程被回收、对端线程结束、无挂起，各成员
stdout/stderr/exit 与单连接基线逐字一致（各 `summary.json` 的 `records` 与
[edge-verification.json](checks/edge-verification.json) 的 `concurrency` 段）。无可观测 flaky；
未把 `seconds` 或外部 EOF 当作内部计数证明。

### 混淆内部资源计数：not_run

在**不修改 ABI/生产代码语义、不新增生产测试后门**前提下，无法对混淆 EXE 观测内部 HTTP/TLS 资源计数归零。
评估与证据见 [internal-resources.json](edge-v1/internal-resources.json)：HTTP 内部计数为私有静态/字段
（`limits.rs`/`pool.rs`/`client/mod.rs`/`tls/mod.rs`），`snapshot`/`server_snapshot`/`pool::count` 仅在
`#[cfg(test)]` 编译，重建夹具归档的 `llvm-nm --defined-only` 中不存在这些符号；`XIAO_B8_TEST_*` 仅配置回环
TLS 夹具；`XIAO_RUNTIME_RELEASE_TRACE_PATH` 只记录 Runtime 堆对象/并发句柄释放事件，无分配事件也不覆盖
HTTP 限额/pool/socket/memory/TLS session 计数；`start_memory_measurement` 无 CLI/env/ABI 入口；
`allocation_testing`/`heap_observation` 需要 test/test-failpoints，未进入夹具归档。因此本批如实 not_run，
不伪造计数。补充：`check-edge.py` 在两平台运行未混淆的 Cargo `#[cfg(test)]` 测试
`b8_1_http_client`、`b8_2_http_server`、`b8_3b_http_abi`（3 passed / 0 failed / 0 ignored），包含内部
`limits::snapshot`/`pool`/response 归零与 TLS WrongName 等校验，但**不能**写成混淆产物内部计数证据。

### macOS 状态

macOS edge（受信错误 SAN、8 类 close/drain 与 3 组 4 并发压力）已真机成功并导入：run `49851999298`
（attempt 1，HEAD `9dc8fdfb`；证据提交 `e2dee4a0`），结果在
[macos-edge-v1/README.md](macos-edge-v1/README.md)（`complete=true`，5 构建 / 85 运行，含能力负例），并经
`verify-macos-edge.py` 本地复核通过；此前 `macos-v1`（run `49816531045`，HEAD `f1f12f58`）证据保持原样。
历史：edge-v1 取证时 macOS edge 尚未运行，当时本节记录为 `not_run`/待办；后续由上述真机 run 补证。当前
`.github/workflows/ollvm-macos-tls.yml` 仅 `workflow_dispatch`（无 `push` 触发；取证期间的临时 `push` 触发已
在 `e2dee4a0` 移除，不要重新加）。该 workflow 尚未进入默认分支，当前不能直接 `workflow_dispatch`，需默认分支
后或临时触发才能重跑。`probe-edge.py` 仍只用于 Windows/WSL；macOS 使用独立的
[macos/probe-macos-edge.py](macos/probe-macos-edge.py) 与 [macos/verify-macos-edge.py](macos/verify-macos-edge.py)。

### 复核、清理与未覆盖

[verify-edge.py](verify-edge.py) 独立复核两平台夹具/清单/源码 SHA、5 构建、85 运行、缓存/身份/正文、
受信错误名称与不受信对照、8 场景重复与并发、能力负例，输出
[checks/edge-verification.json](checks/edge-verification.json)。探针 `finally` 已删除临时私钥与缓存，
[cleanup-edge.py](cleanup-edge.py) 记录保留 EXE 摘要并确认密钥不存在
（[cleanup-windows-edge.json](edge-v1/cleanup-windows-edge.json)、
[cleanup-linux-edge.json](edge-v1/cleanup-linux-edge.json)）。旧 v3–v6/macos-v1 证据与原探针源码未改写。
未覆盖：混淆内部资源计数归零；更多并发规模（>4 进程/连接）或更长时延/多次运行压力；
可选 `-O1` 与其它 pass 组合；完整 CLI 测试全集未重跑（旧 Windows 1 / WSL 9 失败记录保留）；macOS 1B
（Windows/WSL edge 未在 macOS 执行；macOS edge 已由 run `49851999298` 补证 wrong-SAN/8 类 close-drain/
3 组 4 并发并导入 [macos-edge-v1/README.md](macos-edge-v1/README.md)）；本次未发布、
未签收 23E、未改生产 Runtime/ABI/协议/清单/默认权限/registry/128× 或根 README。
