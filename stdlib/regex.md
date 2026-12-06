# 正则模块

`std.regex` 与 `stdlib.regex` 解析到同一模块，登记为 `planned`。`compile` 创建当前 Runtime 线程持有的不可变程序。`find` 和 `captures` 返回 Unicode 标量半开区间，`is_full_match` 核对整串，`replace_all` 依次替换非重叠命中。 [规范源码](regex.xiao) · [冻结契约](../docs/DevDocs/20o-b6-0-freeze.md#三regex) · [教程草案](../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/tutorials/regex.md)
