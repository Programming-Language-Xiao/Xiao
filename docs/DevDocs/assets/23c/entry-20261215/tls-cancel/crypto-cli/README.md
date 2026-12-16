# 23C-TLS-CAP：显式能力与离线 TLS CLI 证据

本批不发布、不签收 23E，不改 Runtime/ABI/清单/registry/128× 限额。新增 CLI `--allow-crypto`，
只授予 `0x100`，与 environment 位独立；无选项仍省略能力字段，沿用核心 `0x7f`。
原生构建将授权经既有 options.capabilities 路径传给核心；VM/字节码/归档运行同理。
核心 validate_capability_mask 与 native metadata 已支持该位，无须改 Rust 产品代码。
重复/未知选项、test 等不支持入口、build -xar 携带授权均拒绝。

## 实际结果

| 平台/证据 | 状态 | 范围 |
| --- | --- | --- |
| [Windows TLS](windows-v3/summary.json) | success / complete=true | plain、FLA miss、FLA hit，各运行 3 场景，共 3 构建 / 9 运行 |
| [WSL TLS](linux-v3/summary.json) | success / complete=true | 同上；均真实 Bun CLI 与链接原生产物 |
| [Windows 能力](windows-capabilities/summary.json) | success / complete=true | 12 次实际 CLI；source 四种授权、快捷运行、真实缓存 .xiaoc、归档、原生 TLS 未授权保护 |
| [WSL 能力](linux-capabilities/summary.json) | success / complete=true | 同上 |
| macOS | not_run | 本机无法运行，见下方设计；不改 workflow、不 dispatch |

TLS 成功：固定根/名称 `server.xiao.test`，TLS1.3 + ALPN http/1.1，回环对端响应
200 / `secure`（6 字节）；程序输出 `0\n0\n1\n1\n200\n6\n`，stderr 空，exit 0。
FLA 与 plain 的 stdout/stderr/exit 逐字一致，FLA 计数 >0，HTTP 组件/归档摘要与
`23c-128x-64MiB-300s-1GiB-v1` 内嵌身份校验，缓存 miss→hit 且 EXE SHA 一致。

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

## 材料与复现

沿用独立 B8 `b8-evidence` / Runtime `tls-test-support` 归档，无重新构建、无源码或
生产根修改。构建命令与拆分符号证据见 [原夹具调查](../investigation.md) 以及
`../windows-fixture/`、`../linux-fixture/`。core/runtime/http/manifest/CA/叶证书 SHA
全部保存在各平台 TLS summary.materials 中；Windows Runtime SHA 为
`4c9e131d28e99b0145936381257a99653ad3a8547a2dd24aae7364f9e9e31cb7`，HTTP SHA 为
`92e772f1f5c90a7b927dc241b5002bb199d3f2bd2c78d55ee4ee67557f70369a`。

[probe.py](probe.py) 使用实际 CLI argv、独立工作目录/缓存/XIAO_HOME；`--sources https`
仅运行本批 TLS 集合。参数 `--repo --core --runtime --sdk --manifest --work --receipt`
均为显式路径；runtime 同目录 `http/` 下须有相应 HTTP 归档。SDK 工具取自固定清单。
[probe-capabilities.py](probe-capabilities.py) 运行能力正负例。逐次响应 JSON、构建/运行
stdout/stderr、exit、内嵌身份与 SHA 位于上表目录。所有网络连接只在本机回环。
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
