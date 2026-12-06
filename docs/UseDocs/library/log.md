---
id: library.log
title: 标准输出日志
status: verified
audience: learner
module: stdlib.log
stage: 20O-B3-5
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md
---

# 标准输出日志

`std.log` 的 `write(str level, str message, str target) -> none` 读取 UTC 墙钟并交付一条日志，需要 `clock` 与 `stdout`。级别为 `debug`、`info`、`warn`、`error`，目标固定为 `stdout`。可从 `std.log` 或 `stdlib.log` 导入，模块身份为 `stdlib.log`。本页为标准库接口版本 1 的教程草稿。

## 完整示例

将示例保存为 `demo.xiao` 后执行 `xiao run demo.xiao`。实际运行使用当前 UTC 时间。下面的输出使用测试入口注入的墙钟 `946684800000` Unix 毫秒。

<!-- b3-executable-example -->
```xiao
from std.log import write as write_log

write_log("info", "task started", "stdout")
try
    write_log("warn", "two\nlines", "stdout")
catch failure as TypeError
    print(error_code(failure))
write_log(level = "error", message = "task stopped", target = "stdout")
```

```text
2000-01-01T00:00:00.000Z INFO task started
X06-RUNTIME-012
2000-01-01T00:00:00.000Z ERROR task stopped
```

记录包含 UTC 毫秒时间戳、空格、大写级别、空格、消息和一个 LF。消息中的 CR、LF、NUL 在读钟前报 `X06-RUNTIME-012`。[源码夹具](../../../tests/fixtures/docs/log/tutorial.xiao) · [固定时钟](../../../tests/fixtures/docs/log/tutorial.input.json) · [独立黄金](../../../tests/fixtures/docs/log/tutorial.stdout)

## 配额与输出失败

单条消息最多 4,096 个 UTF-8 字节，单条完整记录最多 4,128 字节。每次运行最多尝试交付 1,024 条，完整编码总量至多 1 MiB。消息、单条记录、交付次数或累计字节超限均报 `LOG_LIMIT_EXCEEDED`。开始交付后出现的失败也占用配额。

运行输出端写入或刷新失败报 `LOG_OUTPUT_FAILED`，已经写出的字节仍在输出端。CLI 在运行结果之后转发失败时，由 CLI 报告。日志操作从首次运行控制安全点起按单调时钟计时，达到 10 秒操作期限时报 `LOG_TIMEOUT`。[资源与错误表](../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md)
