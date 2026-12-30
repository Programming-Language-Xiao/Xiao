# Unicode 分类和大小写（草稿）

`std.unicode` 与 `stdlib.unicode` 共用身份 `stdlib.unicode`。标准库接口 1，沿用 Runtime ABI 1.25。显式导入，无能力要求，不加入 `day1` 冻结清单。

[源码](unicode.xiao)提供单标量 `category`、`is_letter`、`is_number`、`is_mark`、`is_punctuation`、`is_symbol`、`is_space`、`is_control` 和整串 `lower`、`upper`。空串和多标量没有单一类别。无条件映射可扩展为多个标量，不做规范化。现有 `text` 的 ASCII 规则独立。

Unicode 17.0 数据由[离线生成器](../tools/unicode/README.md)生成，分发时保留 [Unicode 许可](UNICODE-LICENSE.txt)。[完整示例](../docs/UseDocs/library/unicode.md) · [设计与验证](../docs/DevDocs/26-unicode.md)
