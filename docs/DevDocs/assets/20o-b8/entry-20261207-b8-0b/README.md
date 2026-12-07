# B8-0B 帧判定、发送预检与三平台 DNS 回执

本批在隔离原型中闭合 B8-1 前置。CI `47748955447`（HEAD `9c2486a0`）的 Linux x64 与 macOS ARM64 原生作业均成功；Windows 首轮已在本地通过。 [Linux 原件](logs/linux-ci/run.json) · [macOS 原件](logs/macos-ci/run.json) · [帧探针](frame/Cargo.toml) · [DNS 探针](dns/Cargo.toml)

## 帧与发送

- 单一判定点基于 `httparse 1.10.1`（仅语法），帧规则全部由冻结状态机判定；三平台 `frame-smoke` 共 130 条 N01–N11 用例，拒绝时 `delivered=0`、`closed=1`、`staged=0`。
- 发送端定长预检：非法头名/值、保留 framing 头、超限输入均在写前拒绝，`write_calls=0`、`wire_bytes=0`。
- 请求/响应正例生成唯一 CL 或 chunked，无 TE+CL 并存。

## DNS

- 静态 c-ares 1.34.9（c-ares-rs 13.1.0、c-ares-sys 13.0.0，`vendored`+`build-cmake`）：三平台回环解析、取消、超时与清退通过。
- 取消：`X09-DRIVER-001`，等待约 15 ms，槽/晚到结果/额外 dial 均为 0，关闭套接字并归还。
- 超时：`HTTP_TIMEOUT`，等待约 150 ms，清退与取消相同；缺能力探针零 DNS/套接字副作用（N11）。

## 结论与剩余

帧判定、发送预检、三平台可中断 DNS、macOS 原生烟测均已闭合。依赖组合与产品锁/载体、VM/原生教程黄金、独立 HTTP 审阅仍由 B8-1 前的中枢签收与后续批次处理。产品树零变化。
