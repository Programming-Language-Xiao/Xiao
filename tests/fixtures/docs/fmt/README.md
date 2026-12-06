# fmt 教程探测夹具

工程期：20O-B0；存放 fmt 的完整可执行探测示例。

本目录不提供产品函数。probe.xiao 由 xiao-driver 的 20o_b1_probe 集成测试读取，
VM/native 各自逐字比对独立黄金值。UseDocs 同名教程中的完整代码也被逐字校验。
边界与未冻结项见 [教程](../../../../docs/UseDocs/library/fmt.md)。

20O-B6D 的 `extensions.xiao` 和 `extensions.stdout` 来自 B6-0 冻结件。B6 精确入口从正式页提取代码，核对冻结源码与标准输出后执行。 [fmt 扩展](../../../../docs/UseDocs/library/fmt-extensions.md)
