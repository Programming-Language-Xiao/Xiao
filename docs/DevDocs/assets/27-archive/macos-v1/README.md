# 27-ARCHIVE macOS arm64 运行证据

该目录追加保存 `archive-macos.yml` 的 macOS arm64 手动运行产物。原始 artifact 文件保持原字节，文本文件按 LF 归档。

| 项目 | 值 |
| --- | --- |
| GitHub Actions run | `53137724913`，attempt `2` |
| 运行 head | `4fbde493cb52d0ef8e8f23bbd24fa53ab53d6fd3` |
| artifact | `archive-macos-53137724913-2` |
| 平台 | macOS 15，Darwin 24.6.0，arm64 |
| 结果 | `summary.json` 为 `passed`，清单 9 项为 `passed`，版本身份为 `recorded` |
| 原始载荷大小 | 81,919 字节 |

运行元数据、下载与校验步骤、交叉核对结果见 [RUN.md](RUN.md)。逐文件 SHA-256 见 [SHA256SUMS.txt](SHA256SUMS.txt)。原始摘要、清单、日志和 9 个 Python 夹具保留在本目录中。

本目录不包含 `target/`、可执行文件或大体积中间产物。`.gitattributes` 为 JSON、日志、Markdown 和 Python 文本文件强制 LF，并将 TAR/ZIP 夹具标为 binary。
