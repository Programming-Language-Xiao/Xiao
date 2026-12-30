# statistics 教程夹具

工程期：20O-B0、20O-B5、26-STDLIB-STATS。存放 statistics 探测、产品示例和独立黄金输出。

本目录不提供产品函数。probe.xiao 由 xiao-driver 的 20o_b1_probe 集成测试读取，
VM/native 各自逐字比对独立黄金值。UseDocs 同名教程中的完整代码也被逐字校验。
`tutorial.xiao` 和 `tutorial.stdout` 保留 B5-0 冻结字节；`reductions.xiao` 和
`reductions.stdout` 单独覆盖七个浮点入口。`20o_b5_tutorial` 对照[教程](../../../../docs/UseDocs/library/statistics.md)
逐字检查源码、stdout 和两种导入拼写，受控原生测试另需 LLVM 与发布 Runtime。
