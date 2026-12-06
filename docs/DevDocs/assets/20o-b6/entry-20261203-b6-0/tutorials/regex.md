# regex 教程草案

用一条模式提取「名称=编号」，再把多条记录里的名称和编号调换。`std.regex` 与 `stdlib.regex` 提供同一组函数。`compile` 的结果可以在当前 Runtime 线程中复用。

`\p{L}` 匹配 Unicode 字母。在 Xiao 源码的双引号里写成 `\\p{L}`。`find` 返回按 Unicode 标量从零编号的半开区间。开头的 🙂 占一个位置。`captures` 将每对起止位置按组号展平，第 0 组表示整次匹配。无匹配得到空数组，未参与的可选组得到 `[-1,-1]`。

`is_full_match` 要求整串命中。替换模板里的 `${2}` 引用第二组，`$$` 输出一个美元符号。空匹配沿 Unicode 标量前进，整串末端可匹配一次。示例最后用 `error_code` 核对嵌套量词的错误身份。

~~~xiao
import std.regex as rx

program = rx.compile("(\\p{L}+)=([0-9]+)")
source = "🙂猫=42"
span = rx.find(program, source)
print(span[0])
print(span[1])
groups = rx.captures(program, source)
print(groups[2])
print(groups[3])
print(groups[4])
print(groups[5])
print(rx.is_full_match(program, "猫=42"))
print(rx.is_full_match(program, source))
print(rx.replace_all(program, "猫=42 Ω=7", "${2}:${1}$$"))
print(rx.replace_all(rx.compile(""), "猫🙂", "-"))

try
    rx.compile("(a+)+")
catch failure as Error
    print(error_code(failure))
~~~

用 UTF-8/LF 逐字核对 stdout，预期 stderr 为空且退出 0。B6D 将两种导入分别接入 VM 和受控原生 O0/O3。 [源码](../candidates/tests/fixtures/docs/regex/tutorial.xiao) · [输出黄金](../candidates/tests/fixtures/docs/regex/tutorial.stdout) · [运行矩阵](../tutorials.json)
