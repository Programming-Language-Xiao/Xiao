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
| [Windows 能力 v4](windows-capabilities-v4/summary.json) | success / complete=true | 12 次实际 CLI；source 四种授权、快捷运行、真实缓存 .xiaoc、归档、原生 TLS 未授权保护 |
| [WSL 能力 v4](linux-capabilities-v4/summary.json) | success / complete=true | 同上 |
| [Windows 示例命令](obfuscation-example-windows/summary.json) | success / complete=true | 2 条文档命令真实构建/运行；另验证显式无扩展名与默认名 |
| [Windows TLS v3（历史）](windows-v3/summary.json) | success / complete=true | 旧探针仅断言 200/长度；原证据保留 |
| [WSL TLS v3（历史）](linux-v3/summary.json) | success / complete=true | 同上 |
| [Windows 能力（历史）](windows-capabilities/summary.json) | success / complete=true | 原证据保留 |
| [WSL 能力（历史）](linux-capabilities/summary.json) | success / complete=true | 原证据保留 |
| macOS | not_run | 本机无法运行，见下方设计；不改 workflow、不 dispatch |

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
独立的“受信证书但错误 DNS SAN”尚 not_run：现有 fixture 仅映射固定名称，且未提供签发 CA 私钥；
本批未改 DNS/产品或关闭校验。未来可另备隔离签发材料，保持生产根不变。
本次 v4 初次命令行尝试因干净 PATH 缺少 `openssl` 在生成临时证书前退出，环境日志保留为
`windows-v4-command-initial.log`；补齐 Git `usr\bin` 后重跑，未计入产品结果。

## macOS 设计与边界

CLI 无平台分支。后续 CI 应先构建同源码/features 的独立 fixture Runtime/HTTP 归档并
保存 SHA 与符号拆分记录，再在独立目录按上表运行两个探针；使用固定 SDK/macOS 清单、
core 与 fixture archive 路径，不改生产清单。Python ssl 需要 TLS1.3 和 OpenSSL CLI；
服务端使用固定 DER 证书与 PKCS8，发送 close_notify，测试变量仅传入 fixture EXE。
保留能力正负例、信任失败、取消、EXE/身份/cache 原始证据。尚未真机验证。

本批只覆盖 O0 FLA；BCF/三 pass TLS 语义、受信错误名称、内部资源归零、TLS 服务端
close/drain 竞争、macOS 仍待后续补证；不据此声称 TLS 全范围或 R4 关闭。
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
