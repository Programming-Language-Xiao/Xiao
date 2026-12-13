# B8-4B 互操作、性能与压力回执

> 本批只完成部分交付；性能采样与完整压力矩阵由 [B8-4B-2](../entry-20261209-b8-4b2/README.md) 补齐并通过三平台维护回归。验收以 4B-2 的 [signoff.json](../entry-20261209-b8-4b2/signoff.json) 为准。

## 范围与阈值

按冻结条款验证回环 HTTP/TLS、N01–N11 framing 拒绝、慢速输入、配额边界、keep-alive 池、取消、关闭 drain、资源归零和失败原子性。性能验收要求 Windows MSVC、Linux GNU、macOS ARM64 三平台的 VM/O0/O3 明文 32→64 KiB 与 TLS 合法片段 4→8→16 KiB，每档五个独立进程。相邻倍增比上限为 VM 3、原生 3.5，单调用新增 RSS 上限 64 MiB，正常单次宿主工作段上限 250 ms，取消清退中位数上限 100 ms、最大 1 s。

## 已执行结果

本机 Windows 11 x64 MSVC 使用 Rust 1.96.0、LLVM 22.1.2、VS CMake 4.2.3 和 Ninja 1.13.2。锁定离线构建后，`http::client::tests::b8_1_http_client` 与 `http::server::tests::b8_2_http_server` 各 1 项通过。客户端测试输出 DNS 取消清退 0.716 ms、socket buffer 峰值 131072 字节。服务端 socket buffer 峰值 131072 字节。两项测试均在进程结束前核对资源快照归零。

workspace 默认测试、HTTP crate Clippy、Rust fmt、docs、UseDocs、layout、文档覆盖率、workflow actionlint 和 `git diff --check` 在本机均退出 0。具体命令原始日志和退出码保存在 `logs/`。候选测试二进制保存在 `candidates/xiao_runtime_http-tests.bin`，工具 SHA-256 在 `logs/tool-sha256.txt`。

客户端回环覆盖 3xx 原样交付、HEAD 无正文、分块响应、排序后的响应头、Set-Cookie 顺序、同连接复用、请求体上限及 TLS 客户端与本地 Rustls 测试对端。该 TLS 对端不是 Xiao HTTP 服务端。冻结 §四明确将服务端 TLS 留待 B7 独立批，因而本批按冻结范围没有实现或测试 Xiao 服务端 TLS，这与任务中的 TLS 双向互操作要求存在契约边界缺口。服务端覆盖明文双向交换、HEAD/204/205/304、分块解码、头排序与重复字段、N01–N07 拒绝矩阵、慢速头/体、接纳与速率队列边界、关闭和 drain。client/server 单测各自执行 N01–N07；当前没有独立标记为 N08–N11 的逐编号报告。

## 失败与重试

- 首轮 Windows 构建调用 MSYS2 CMake，在 c-ares 构建脚本处以 `0xc0000139` 退出，HTTP 测试未启动，原始输出保存在 `logs/b8_1_http_client.*`。
- 使用 VS CMake 的首次重试在配置/构建阶段持续无输出，人工中断，未启动用例，保存在 `logs/b8_1_http_client-retry1.*`。
- 一次 Ninja 尝试的 PowerShell 日志路径解析错误导致 Cargo 未启动。此操作错误未作为测试结果，未伪记成功。
- 将 CMake 明确指向 VS 安装并使用 Ninja 后，客户端用例通过。随后服务端用例通过。

## CI 接线与缺口

`tools/gates/b8-native.py` 现在在维护回归的 Windows、Linux、macOS 原生矩阵中精确执行 client/server 两个 HTTP 回归入口，并保存原始 stdout、stderr、退出码及门禁身份。该 workflow 上传范围包含 B8 候选静态库，以保留本批构建产物。当前没有触发或取得本次修改对应的 GitHub Actions run/job/attempt，因此两平台结果、CI 产物和工作区最终门禁尚未验证。

本批没有实现或运行 B8 HTTP 性能采样器。VM/O0/O3 倍增、64 MiB RSS、250 ms 宿主段、跨平台 TLS 片段采样和取消清退全分位统计均未覆盖。已观察到的 0.716 ms 是单个 DNS 取消清退读数，不能替代五进程中位数与最大值验收。没有外部 DNS、传输或共享服务参与。

当前结果为部分完成，不能作为 B8-4B 三平台或性能通过回执。
