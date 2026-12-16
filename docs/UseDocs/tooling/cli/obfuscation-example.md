---
id: tooling.cli.obfuscation-example
title: 固定候选的最小原生混淆示例
status: draft
audience: developer
module: ts.xiao-cli
stage: 23D-0
related:
  - README.md
  - build.md
---

# 固定候选的最小原生混淆示例

这是限域工程示例，不是发布教程或verified能力。需要已准备并绑定固定LLVM23、观察插件、SDK/链接输入和Runtime的23B/23C候选环境；仅安装任意clang不够，未接纳工具会拒绝。普通构建不需要启用混淆。命令、错误与信任前提见[build混淆章节](build.md#混淆构建限域候选未-verified)。

将[示例文件](obfuscation-example.xiao)保存为`obfuscation-example.xiao`：

```xiao
for value in [1]
    print(value)
```

在该源码所在的、无项目配置干扰的隔离目录执行。Windows（PowerShell/cmd）：

```text
xiao build obfuscation-example.xiao -o plain.exe -O0
xiao build obfuscation-example.xiao -o obfuscated.exe -O0 -fla -bcf -sub --obf-seed 1
```

Linux/macOS：

```text
xiao build obfuscation-example.xiao -o plain -O0
xiao build obfuscation-example.xiao -o obfuscated -O0 -fla -bcf -sub --obf-seed 1
```

`-o`按给定路径原样输出，Windows不会给显式路径自动追加`.exe`；只有省略`-o`时的默认名`build/<源码基名>`在Windows带`.exe`。因此Windows运行`plain.exe`和`obfuscated.exe`（PowerShell写`.\plain.exe`、`.\obfuscated.exe`），Linux/macOS运行`./plain`和`./obfuscated`。预期两者stdout均为下列UTF-8/LF字节，stderr为空，exit为0：

```text
1
```

第二次以相同源码/seed/核心/材料构建混淆产物，可用`--json`查看`cache_hit=true`。首次须使用独立空缓存目录才可预期miss；已经运行过的工作目录不应强行期待miss。不要将`--emit-llvm`加到混淆命令：该组合会在预检被OBF-009拒绝。不要把本例的成功外推到任意函数、优化级别或pass组合；例如O1–O3可能把SUB候选加上nuw标志，结果变为OBF-008。

## 已验证的同一源码

本文件字节复用23C sources/sub-iterator.xiao，含末尾LF：两行源码的迭代器推进生成真实SUB候选。128×策略下Windows/WSL和macOS ARM64都已实际CLI三pass构建并执行，计数分别SUB/BCF/FLA=1/31/1，输出与plain逐字相同、重复hit且EXE摘要相同。不是以独立opt或协议代替CLI：

- [Windows/WSL 4A身份、缓存、IR及机器码](../../../DevDocs/assets/23c/entry-20261215/threshold-128/README.md)
- [Windows/WSL 3B五次冷构建及拒绝边界](../../../DevDocs/assets/23c/entry-20261215/perf-128-revalidation/README.md)
- [macOS run49457157655，HEAD59a7699e，同源O0三pass](../../../DevDocs/assets/23c/entry-20261215/macos-128-49457157655/README.md)
- [macOS run49492151195，HEAD557ba067，五次冷构建/RSS](../../../DevDocs/assets/23c/entry-20261215/macos-perf-49492151195/README.md)

源码相同不表示不同核心/平台的EXE摘要相同。性能/体积数据与采样误差见[build成本说明](build.md#成本适用范围与风险)；本例没有密码学或防所有逆向分析保证。第三方来源仍有236/282不可证，保留[根披露](../../../../README.md#第三方与来源披露)、xollvm鸣谢和[Xiao Issues联系方式](https://github.com/Programming-Language-Xiao/Xiao/issues)。

## 文档门禁与未完成事项

本页保持draft，不进入registry/verified自动注册。23D-0只复用既有实际证据并运行文档/链接/源码一致性检查，没有为新文档再执行三平台编译，也没有新增VM/教程自动gate。后续23D-1应给文档示例接入可复现门禁：普通/VM基线按既有能力，混淆仅原生路径；固定环境下断言输出、exit、效果身份与缓存，不允许混淆VM来凑覆盖。

Windows/WSL已完成显式crypto授权后的TLS1.3成功、不受信证书失败和受控取消plain/FLA对照，见[增量证据](../../../DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/README.md)。23C仍需补macOS TLS实际CLI、受信错误名称、精确close/drain竞争和混淆内部资源归零、>64MiB真实拒绝、macOS1B/深CFG、EH加载、事务kill/断电等；独立复审与来源/签名/23E最终签收仍未完成。此页不授予发布，不将教程输出正确等同于供应链安全或完整验收。
