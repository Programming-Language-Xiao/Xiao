# B3-6 驱动集成测试

工程期为 20O-B3-6B、20O-B3-6C 和 20O-B3-6D。本目录提供六模块集成测试。
`types_ir_tac.rs` 复用 A 批导出清单，验证调用类型、IR 所有权和生产 TAC。
`replays.rs` 核对源码 VM、缓存和删源回放。`native.rs` 使用同一组夹具执行原生 O0/O3 和产品验证。
`run_control.rs`、`control_boundaries.rs` 与 `control_native.rs` 核对最小能力、运行控制、宿主提交与释放。原生探针读取 C 批封存产品。
[集成测试入口](../20o_b3_carrier.rs) ·
[B3-6B 回执](../../../../../../docs/DevDocs/assets/20o-b3/entry-20261130-b3-6/README-B.md) ·
[B3-6C 回执](../../../../../../docs/DevDocs/assets/20o-b3/entry-20261130-b3-6/README-C.md) ·
[B3-6D 回执](../../../../../../docs/DevDocs/assets/20o-b3/entry-20261130-b3-6/README-D.md)
