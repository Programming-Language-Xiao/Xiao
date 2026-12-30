# Unicode 数据生成

`node tools/unicode/generate.mjs --write` 更新 `stdlib/unicode.xiao` 的两个标记区。省略 `--write` 可只读检查生成结果。用 Unicode 版本为 `17.0` 的 Node 离线执行，已验证 Node `24.21.0` / ICU `78.3`。升级时同时复核驱动测试及版本记录。[源码](../../stdlib/unicode.xiao) · [26-UNICODE](../../docs/DevDocs/26-unicode.md)

`node tools/unicode/verify-ucd.mjs --fetch` 从 Unicode 官网读取四个固定版本文件。也可运行 `node tools/unicode/verify-ucd.mjs <ucd-dir>` 离线校验。目录下保留官方文件路径 `extracted/DerivedGeneralCategory.txt`、`PropList.txt`、`UnicodeData.txt` 和 `SpecialCasing.txt`。

校验器检查这四个文件的 SHA-256，从参考数据独立计算所有合法标量的分类、White_Space 规则和非 ASCII 无条件完整大小写表。使用驱动测试验证实际调用及 ASCII 转换。两个维护脚本都无需 npm 依赖。[驱动测试](../../core/rust/crates/xiao-driver/tests/26_unicode.rs)
