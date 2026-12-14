# 续跑现场说明

本轮没有调用 paired-candidates.py 或启动 CRT 核心重编。开始时已有未跟踪的 crt-build 日志与 crt.json；随后观察到 matrix-clang-linker-crt.json 补入 CRT 失败记录并 complete=true。保留该现场，不回滚/覆盖原文件；HEAD 版本另存 checkpoint-matrix-clang-linker-crt.json，便于区分检查点与续跑落盘结果。无法仅凭这些文件确定此前进程的中止/恢复原因。

linker-restored.json 本轮首次读取时已为三条记录且 complete=true。本轮独立复核使用新 label/new summary linker-restored-verified.json；旧 JSON 未由本轮探针覆盖。WSL 默认发行版 docker-desktop 没有 bash，实际测试显式使用 Ubuntu-26.04。无本轮 Windows/WSL 重编并行。
