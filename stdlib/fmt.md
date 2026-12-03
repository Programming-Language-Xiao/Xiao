# `fmt` 模块

B1 提供 Unicode 标量填充与固定整数的进制格式化，B6 提供单实参模板。 [规范源码](fmt.xiao)

## B1 已验证接口

| 签名 | 行为 |
| --- | --- |
| `pad_left(str text, int width, str fill) -> str` | 左侧补足码点宽度，原文不截断 |
| `pad_right(str text, int width, str fill) -> str` | 右侧补足码点宽度，原文不截断 |
| `format_int(int value, int radix) -> str` | 2～36 进制、小写无前缀、负号最前，支持 MIN |

负 width 为 `FMT_INVALID_WIDTH`，非单码点 fill 为 `FMT_INVALID_FILL`，非法 radix 为
`FMT_INVALID_RADIX`，均属 Error。即使无需填充也检查 fill；不按字素或显示列计算宽度。
text 最多 65,536 UTF-8 字节，width 最多 65,536，结果最多 262,144 字节；
超限为 `ResourceError / FMT_LIMIT_EXCEEDED`，先检查结果预算再构造。

填充使用二进制倍增；整数始终留在非正域提取数字，避免对 MIN 取正绝对值，最多 64 次。
源码与各项实际资源/性能测量已分别取证。接口版本 1，身份 `stdlib.fmt`，用户路径 `std.fmt`。
契约见 [B1](../docs/DevDocs/20o-b1-freeze-draft.md#36-fmt三项)，教程见
[文本宽度与整数格式](../docs/UseDocs/library/fmt.md)，状态verified。

状态升级与实际门禁见[B1-CLOSE收口](../docs/DevDocs/20o-b1-closeout.md)；Runtime ABI1.18、生成器20，产品函数与预算未因状态升级改变。

## B6 计划登记

`format_text`、`format_integer`、`format_float` 分别使用文本、整数进制和有限 binary64 定点格式。每个字段重复同一实参，双花括号输出单个花括号，填充按 Unicode 标量计宽，定点舍入取最近偶数。导入路径 `std.fmt` 与 `stdlib.fmt` 共用一个模块身份。 [冻结契约](../docs/DevDocs/20o-b6-0-freeze.md#五fmt-扩展) · [教程草案](../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/tutorials/fmt.md)
