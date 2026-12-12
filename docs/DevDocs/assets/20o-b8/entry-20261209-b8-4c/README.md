# B8-4C 教程、registry 与工程门禁回执

B8-4C-FIX 追加结果见 [修复回执](fix/README.md)。下文保留原批次历史，不代表修复后的依赖与链接状态。

基线为 `3ff23d5eac4c2203ffdaab708e473cd00a6ed6e6`。本批未 commit、未 push，未修改冻结契约、ABI、限额、错误、能力或锁文件。当前为受限交付，不能签收为全绿。

## 变更

- 正式 HTTP 教程从冻结草案逐字复制，frontmatter 保留 module/stage/version，status 为 planned。
- 登记 stdlib.http 与 rust.xiao-runtime-http，关联实现、VM/原生教程、C ABI、内核测试、固定夹具及两份 UseDocs；均保留 planned。
- 最小能力沿冻结夹具：HTTP client 0x02c、HTTPS client 0x12e、server 0x028。

## 三平台教程证据

维护回归 run 48938081181 的 B8 实际执行在 attempt 1：macOS job 150516154265、Linux job 150516154308、Windows job 150516154382；对应 B8 步骤均 success。attempt 2 的 Linux workspace job 150547419855 success。整条 run failure 的历史 B5D 原因沿 B 签收记录，不冒充本批全绿。

原有 CI 工件核对了三平台共 18 条 VM、36 条原生 O0/O3 教程，涵盖三个完整示例和两种别名。原生 stdout.bin 与固定黄金逐字相等、stderr.bin 空、exit 0；VM 精确测试恰好 1 passed，记录六个示例/别名结果。测试和夹具与 CI 提交 cf357739 的 LF 源码一致。详情见 ci-tutorial-provenance.json、ci-tutorials.json、ci-vm-tutorials.json、ci-tutorials/。本批未在 macOS 新执行。

## 阻断与失败

1. 官方在线索引确认 serde、serde_core、serde_derive 1.0.229 均 yanked，见 supply/yanked.json；未换锁或忽略检查。
2. cargo-audit 0.23.0 在线复扫两份锁均命中 serde_json 1.0.151：RUSTSEC-2026-0649、0650、0659。数据库提交 9af89d8dc6de67777f9d58b78106c8add835ea2b，1641 条公告。公告未给 CVSS，本回执不推断严重度或可达性；依赖门禁非零，禁止升级。见 supply/rustsec-summary.json 和 logs/rustsec-*.log。
3. 冻结草案链接基于原资产目录；逐字复制后正式页的五个链接失效且无主题索引入链，UseDocs 门禁失败。仅修链接目标及索引的确认仍待用户回复，未擅改冻结正文。
4. Windows Bun 全量测试首轮 292 pass、14 fail、5 skip、1 error；activation/git 隔离复跑 4 pass、13 fail、4 skip。保留原始日志，不按已知 flake 放行。

## 执行与重试

原始命令、退出码与时间见 logs/commands.json 及各 .exit。本机 Windows workspace 默认测试最终退出 0（2225.66 秒）。Clippy、fmt、docs、layout、文档覆盖率、TypeScript、benchmark 锁定构建、check:lock、git diff --check 均退出 0。actionlint 的 Bun 包无 CLI 可执行入口，首次失败；改用官方 rhysd/actionlint 1.7.12 Windows 二进制复跑退出 0。最终结果见 verification.json。run-gates.py 保存实际门禁命令。

许可清单覆盖两锁合并 94 个 registry 包，校验发行包摘要并保存许可原文及在线索引。初次扫描因本机使用 rsproxy 缓存目录而失败；重试识别撤回版本并停止；随后仅完成 inventory，不将其退出 0 解释成依赖门禁通过。见 scan-supply.py、supply/licenses.zip、supply/licenses.json、supply/online-index.json。

CI 工件下载重试曾遇到已有解压文件，原始下载未损坏已核对的证据。工件内保存实际 attempt 1，未将 attempt 2 误标为重新执行。

## 未覆盖

本批没有新推送或新 CI；macOS 使用明确绑定提交的历史执行证据。A 审阅和 B 签收所列持续高并发 DoS、外部日志扫描、公网互操作、生产服务端 TLS 等范围限制继续有效。依赖公告的可达性、安全定级及升级修复需要另批处理，本批不改依赖锁。B8 最终收口与产品发布未授权。
