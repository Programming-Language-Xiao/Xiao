# 22C-FLAKE-01　并发取消释放顺序偶发

## 现象

`f1946911` 的工作区门禁 `46338562171` attempt 1 在 Linux 上失败一项：

`queued_task_cancel_never_runs_body_and_wait_is_027`，断言边界副本释放顺序 `[34, 36]`，
而该 transfer 在 IR 中是 `parameters=[34, 36]`、`cleanup_order=[36, 34]`。
attempt 2 重跑通过，失败日志保留在
`docs/DevDocs/assets/20o-b3/entry-20261128-b3-5/logs/e/ci/attempt1/workspace-22c-flake.log`
（见 [B3-5E 回执](../../20o-b3/entry-20261128-b3-5/REPORT-E.md)）。两次运行使用同一提交，判定为偶发。

## 根因

macOS 定向实验（临时分支 `diag/22c-macos`，不合并）逐层打印后定位：

1. 编译确定性：同一源码 2,000 次编译，`boundary_transfers` 的 `parameters`/`cleanup_order` 全部相同。
2. 运行时计划正确：`release_arguments` 收到 `params=[34,36] cleanup=[36,34] copies=2`，两次 `take` 顺序为 36 → 34。
3. **事件反转发生在写入容器之后**：子 VM 的 sink 就是父 VM 共享的子事件缓冲；子 VM 结束时
   `flush_child_events` 从这条缓冲取走事件，再经 `ChildSink` 写回**同一条缓冲**。多个子 VM 并发
   flush 时，写回顺序与取走顺序交错，最终 sink 收到 `[34,36]`。
4. 现场日志：`child push v=36 len=63` 之后同缓冲长度变为 3（被其他子 VM 取走），另一线程同时
   `child push v=36`，`sink push` 先 34 后 36；失败轮 `all_releases=[(251,34),(252,36)]` 相邻。
   [修复前失败现场](logs/macos-before-fix-round9.log) · [修复后第 200 轮](logs/macos-after-fix-round200.log)

## 修改

1. `core/rust/crates/xiao-vm/src/semantics/concurrent.rs`：`ConcurrentContext` 记录 sink 写回的缓冲；
   当它与 `events` 是同一个 `Arc` 时，子 VM 的 `flush_child_events` 直接返回，事件留给父 VM 最终
   flush。子 VM 的"取出再放回"本身是空操作，跳过不丢事件；`dropped` 与 detached 报告仍由父 VM
   统一记录。
2. `core/rust/crates/xiao-driver/tests/22c_vm_concurrency.rs`：该用例补 `wait(first)` 与
   `join(release)`，失败时打印全部边界释放事件，便于后续定位。

## 验证

| 检查 | 结果 |
| --- | --- |
| macOS 单用例隔离循环（修复后） | 200 轮，0 失败 |
| macOS 单用例隔离循环（修复前） | 200 轮中第 9 轮复现，`all_releases=[(251,34),(252,36)]` |
| Windows 整包压力 | 30 轮 × 29 项，0 失败 |
| WSL 整包压力 | 20 轮 × 29 项，0 失败 |
| `xiao-vm` 单测 / `22c_vm_concurrency` / `22d_llvm_concurrency` | 39 / 29 / 7 通过，0 失败 |
| `rustfmt --check`（改动文件） | 0 |

## 剩余风险

修复的是"子 VM 自循环 flush"这一确定性缺陷；macOS 200 轮零失败与修复前第 9 轮复现形成对照。
后续 CI 若再现同一断言，应检查是否还有其它共享缓冲的读写路径。
