# fmt 扩展教程草案

用同一套模板语法填充文本、换整数进制并控制小数位。模板里的 `{{` 和 `}}` 各输出一个花括号。中间的字段用 `界` 居中填充至 6 个 Unicode 标量，奇数余量多分给右侧一个位置。

整数的 `X` 输出大写十六进制。`0>` 选择字符 `0` 右对齐，负整数在各进制都保留负号。浮点字段 `.1f` 保留一位小数并按最近偶数舍入，`.2f` 显示负零和两位小数。最后用单独的右花括号验证 `FMT_INVALID_TEMPLATE`。 [B1 教程](../../../../../UseDocs/library/fmt.md)

~~~xiao
import std.fmt as fmt

print(fmt.format_text("{{{:界^6s}}}", "猫"))
print(fmt.format_integer("{:0>6X}", 255))
minimum = -9223372036854775807 - 1
print(fmt.format_integer("{:x}", minimum))
print(fmt.format_float("{:.1f}", 1.25) + " / " + fmt.format_float("{:.2f}", -0.0))

try
    fmt.format_text("}", "猫")
catch failure as Error
    print(error_code(failure))
~~~

用 UTF-8/LF 逐字核对 stdout，预期 stderr 为空且退出 0。B6D 将两种导入分别接入 VM 和受控原生 O0/O3。 [源码](../candidates/tests/fixtures/docs/fmt/tutorial.xiao) · [输出黄金](../candidates/tests/fixtures/docs/fmt/tutorial.stdout) · [运行矩阵](../tutorials.json)
