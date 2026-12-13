# B8-4B-2 本地压力与性能补证

## 当前结论

Windows 11 x64 MSVC 与 Ubuntu 26.04 WSL2 x86_64 GNU 的压力矩阵、性能样本和本机工程门禁均已实测通过。性能门禁按每档五个独立进程保留原始调用计时与 RSS，HTTP 请求体、HTTPS 响应体及 B7 TLS feed 片段分为独立矩阵。三平台维护回归已接入本批压力及性能脚本。

三平台维护回归已实测：run `48938081181` attempt 2 的 Windows/Linux/macOS B8 步骤均为 success，性能与压力门禁通过；macOS ARM64 由该 run 覆盖。整条 run 因历史 B5D 数值性能步骤失败而结论为 failure，与 B8 无关，详见文末。分平台读数、工具与映像身份、失败尝试及未覆盖项见 [verification.json](verification.json)、[tool-identity.json](tool-identity.json) 与 `ci-48938081181/`。

## 冻结阈值

| 项目 | 阈值 |
| --- | ---: |
| VM 相邻倍增比 | ≤3.0 |
| 原生 O0/O3 相邻倍增比 | ≤3.5 |
| 单调用增量 RSS | ≤64 MiB |
| 正常宿主工作段 | ≤250 ms |
| 五次取消清退中位数 | ≤100 ms |
| 取消清退最大值 | ≤1 s |
| 每个后端、大小档独立进程 | 5 |

所有有效性能样本均满足倍增比、RSS 和宿主调用上界。工作段以整个 Xiao API 调用耗时作为保守上界，其中包含回环对端等待。DNS、传输等待和熵操作没有分别拆出精确耗时，本回执将此项记为未单独实测。

## 已实测性能矩阵

表内为相邻规模的五进程中位调用时间比。

| 宿主 | 负载 | VM | O0 | O3 |
| --- | --- | ---: | ---: | ---: |
| Windows 11 x64 MSVC | HTTP 32→64 KiB | 0.994 | 1.091 | 0.931 |
| Windows 11 x64 MSVC | HTTPS 响应体 4→8 KiB | 1.035 | 1.001 | 1.016 |
| Windows 11 x64 MSVC | HTTPS 响应体 8→16 KiB | 1.041 | 1.061 | 1.056 |
| Windows 11 x64 MSVC | B7 TLS feed 4→8 KiB | 1.154 | 1.287 | 1.316 |
| Windows 11 x64 MSVC | B7 TLS feed 8→16 KiB | 1.287 | 2.271 | 1.941 |
| Ubuntu 26.04 WSL2 x86_64 GNU | HTTP 32→64 KiB | 1.021 | 1.357 | 0.839 |
| Ubuntu 26.04 WSL2 x86_64 GNU | HTTPS 响应体 4→8 KiB | 0.962 | 1.004 | 1.007 |
| Ubuntu 26.04 WSL2 x86_64 GNU | HTTPS 响应体 8→16 KiB | 1.035 | 0.970 | 1.057 |
| Ubuntu 26.04 WSL2 x86_64 GNU | B7 TLS feed 4→8 KiB | 1.262 | 1.867 | 1.500 |
| Ubuntu 26.04 WSL2 x86_64 GNU | B7 TLS feed 8→16 KiB | 1.835 | 1.760 | 1.991 |

每个平台均为 120 个进程样本，全部通过。Windows 最大增量 RSS 为 10,280,960 字节，最慢宿主 API 调用上界为 28.13 ms。WSL2 对应值为 7,614,464 字节和 47.74 ms。

- Windows 完整进程记录、报告、二进制身份、构建日志和失败重试见 [windows-performance.zip](windows-performance.zip)。
- WSL2 最终 120 个进程记录和报告见 [wsl-performance.zip](wsl-performance.zip)。先前失败、部分和重试日志见 [wsl-performance-attempts.zip](wsl-performance-attempts.zip)。

## 压力矩阵

N01–N08、N11 在 client 与 server 两侧逐编号登记。N09 是客户端 TLS 正负例，server 标为不适用。N10 是客户端 DNS、解析快照、真实 peer 地址与池 checkout 复核，server 标为不适用。N10 新增测试钩子只在 `#[cfg(test)]` 下将下一次观测 peer 端口改为 0，生产执行不启用该路径。测试分别覆盖首次拨号和池 checkout 的 peer mismatch，断言连接清退、零请求写入、无响应发布及资源槽归零。

Windows 与 WSL2 的 B8 client/server/ABI 三个精确入口各为 1 通过、0 失败。每个平台另以五个独立进程测得 DNS 取消至清退中位数和最大值。

| 宿主 | DNS 取消中位数 | 最大值 | 结果 | HTTP 资源归零 |
| --- | ---: | ---: | --- | --- |
| Windows 11 x64 MSVC | 0.767 ms | 0.930 ms | 通过 | client/server 测试断言通过 |
| Ubuntu 26.04 WSL2 x86_64 GNU | 0.266 ms | 0.300 ms | 通过 | client/server 测试断言通过 |
| macOS ARM64 原生 runner | 未运行 | 未运行 | 未验证 | 未验证 |

现有入口包含慢速头/体、连接与队列上限、速率限制、限额及上限加一、keep-alive 复用、连接交换次数上限、池空闲清退、DNS 变化、取消、server drain、失败不发布和资源归零。持续高并发拒绝服务压力未运行。服务端 TLS 未覆盖，冻结 §四将其排除在 B8 生产范围之外。

- Windows 压力矩阵与逐进程取消数据见 [windows-pressure/verification.json](windows-pressure/verification.json)。
- WSL2 压力矩阵与逐进程取消数据见 [wsl-pressure/verification.json](wsl-pressure/verification.json)。
- 2026-12-12 重置环境后由中枢独立复跑 Windows `b8-pressure.py`：client/server/ABI 三入口通过，取消清退中位 0.652 ms、最大 0.763 ms，资源归零断言通过，与归档数据一致。

## 工程门禁

Windows 本机 workspace 默认测试、workspace Clippy、Rust fmt、docs、UseDocs、layout、文档 coverage、actionlint、采样器 Python 编译和 `git diff --check` 均退出 0。命令原始输出及退出码在 `gates/`。这些为 Windows 本机门禁，不代表三平台 CI 执行。

## 失败与重试

- Windows 性能首轮子进程没有继承 `SYSTEMROOT`/`WINDIR`，Winsock 初始化及对端 accept 失败。传递两个系统变量后，120 个样本全部通过。
- WSL2 性能首轮误用 `argv()` 但未声明 `process` 能力，样本被 Runtime 拒绝。
- 后续 WSL2 一轮完成 TLS/HTTP-body 矩阵，但当时尚未加入独立 TLS feed 档位。
- WSL2 后续轮次有一个 HTTP 64 KiB VM 进程在回环 accept 等待中超时。对端等待改为跟踪被测进程退出后，最终 120 个样本全部通过。
- WSL2 的 WSL 配置打印重复 `boot.systemd` 键警告，Rust 用例和性能脚本仍正常执行。

## CI 实测（2026-12-12）

维护回归 run `48938081181`（attempt 2，head `cf357739`）的三平台 native-regression 均执行了 B8 精确入口、压力报告与性能采样：

| 平台 | 作业 | B8 步骤 | 结果 |
| --- | ---: | --- | --- |
| Windows MSVC x64 | `150547421623` | 46/47 success | 性能/压力通过 |
| Linux GNU x64 | `150547459643` | 46/47 success | 性能/压力通过 |
| macOS ARM64 | `150547421300` | 46/47 success | 性能/压力通过 |

- Linux 工作区默认测试 `150547419855` attempt 2 success（attempt 1 被取消后单 job 重跑）。
- 三平台 `performance.passed=true`、`pressure.passed=true`、client/server/ABI 三入口全过；取消清退中位 Windows 0.227 ms、Linux 0.209 ms、macOS 0.262 ms；最大 macOS TLS feed O3 8→16 倍增 2.831（上限 3.5）。
- 该 run 的**整体结论仍为 failure**：macOS 作业 step 40 `Run and audit B5D numeric release performance` 失败，发生在 B8 步骤之前，属历史 B5D 欠账，不计入 B8-4B 结论；B5D 需另批处理。
- 原始三平台 `performance.json`/`pressure/verification.json` 摘录与作业身份见 [ci-48938081181/ci.json](ci-48938081181/ci.json)。

## B8-4D-FIX 交叉引用

上述数值保留历史采样身份与未单列分项的限制；新增分项测量见 [4D-FIX](../entry-20261212-b8-4d-fix/README.md)。当前锁 CI `48958840197` 的三平台 B8 artifact 实际为 attempt 1，最终 run 为 attempt 2 success，逐份 artifact/job 对应见 [4C 更正](../entry-20261209-b8-4c/README.md#b8-4d-fix-工件身份更正)。本回执的旧 run `48938081181` 也须区分最终 attempt 2 与三平台 artifact attempt 1；不将历史数值视为新分项测量。
