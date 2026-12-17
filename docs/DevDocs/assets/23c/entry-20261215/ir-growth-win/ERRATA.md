# ERRATA：ir-growth-win 行尾结论措辞

早期归档的 `summary.json`、`windows/probe.json`、`windows/diag.json`、`windows/calibration-diag.json` 与 `verify.json` 中保留了“任何 final>64MiB 的样本必然 raw>64MiB，会先被 raw 大小守卫拒绝”的原始表述（作为当时原始输出不改写）。该全称断言超出本批实测范围：它只由本批固定 Windows `opt.exe` 输出 CRLF 与该样本的行数/尺寸关系支持，不外推其它工具链、行尾模式或检查时序。

已修正 `probe-ir-growth-win.py` / `verify-ir-growth-win.py` 的生成文案与 README 主文；原始 JSON 作为历史原始记录保留，以本勘误与 README 更新后的限域表述为准。本批只主张：该样本 raw/canonical/final 均 <64MiB 且 `final > input*128` 成立，Windows 实际 CLI 命中 128× 分支 `ir-growth-or-size`，不声称 Windows 触发了 final>64MiB 的 size 分支。
