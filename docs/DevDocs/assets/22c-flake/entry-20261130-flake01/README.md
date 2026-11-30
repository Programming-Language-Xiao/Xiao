# 22C-FLAKE-01　并发取消释放顺序偶发

## 现象

`f1946911` 的工作区门禁 `46338562171` attempt 1 在 Linux 上失败一项：

`queued_task_cancel_never_runs_body_and_wait_is_027`，断言边界副本释放顺序 `[34, 36]`，
而该 transfer 在 IR 中是 `parameters=[34, 36]`、`cleanup_order=[36, 34]`。
attempt 2 重跑通过，失败日志保留在
`docs/DevDocs/assets/20o-b3/entry-20261128-b3-5/logs/e/ci/attempt1/workspace-22c-flake.log`
（见 [B3-5E 回执](../../20o-b3/entry-20261128-b3-5/REPORT-E.md)）。两次运行使用同一提交，判定为偶发。

## 诊断事实

- 现场转储该源码的 IR 与 TAC：三条边界 transfer 分别为 `[23,26]`、`[25]`、`[34,36]`，
  IR 与 TAC 的 `parameters`/`cleanup_order` 完全一致，均为逆序；运行时计划没有错位。
- `VmEvent::BoundaryCopyReleased` 的全部记录点都经 `release_arguments`，该函数按
  `cleanup_order` 迭代；`xiao_driver::run` 编译并执行一次，不存在双跑合并事件。
- 现有证据无法复现该顺序：Windows 顺序单测 5 次、Windows 同一场景 300 轮循环、
  WSL 顺序单测 40 次均通过。根因未能坐实，按"不可验证"保留，不宣称已查明。

## 修改

1. `core/rust/crates/xiao-vm/src/semantics/concurrent.rs`：`release_arguments` 只在
   `take()` 真正取到副本时才上报释放事件。此前副本已被另一条失败或取消路径取走时，
   仍会追加一条幽灵事件，可能让同一值被重复上报并打乱观测顺序。正常路径行为不变。
2. `core/rust/crates/xiao-driver/tests/22c_vm_concurrency.rs`：该用例在 `finally` 之后补
   `wait(first)` 与 `join(release)`，收集事件前所有子任务已经收束，消除"子任务仍在运行时
   采样事件"的时序依赖。断言仍要求顺序等于 `cleanup_order`。

## 验证

| 检查 | 结果 |
| --- | --- |
| `cargo test --locked --workspace` | 退出 0，全部 `test result: ok`、0 失败 |
| `22c_vm_concurrency` 单文件 | 29 通过、0 失败 |
| `xiao-vm` 单测 | 13 + 8 通过、0 失败 |
| Windows 整包压力 | 30 轮 × 29 项，均为 0 失败 |
| WSL 整包压力 | 20 轮 × 29 项，均为 0 失败 |
| `cargo fmt --check` / clippy（xiao-vm、xiao-driver） | 0 |

## 剩余风险

CI 上的低频顺序异常未能在本机复现，两项修改分别消除"重复上报"和"采样时子任务未收束"两类
可能来源，但不构成根因证明。若后续 CI 再出现同一断言，应以当次 `events` 全序列和 TAC 计划
为目标继续定位。
