# 23C-2A Windows/WSL 语义与有效性矩阵

本批只新增探针/证据，不改产品、Runtime、ABI、registry 或限额，不 commit/push/发布。完整逐格结果以 [matrix-verdict.json](matrix-verdict.json) 和各平台原始 summary 为准；`complete` 表示执行完全部选定格子，拒绝仍是拒绝，不能算成功混淆或关闭 R4。

最终 [audit.json](audit.json) 通过：Windows、WSL 均完成 160/160 个首次构建。Windows 为 66 success（20 plain、46 混淆）、94 rejected（OBF-007 18、OBF-008 76），另 46 次 repeat hit；WSL 为 65 success（20 plain、45 混淆）、95 rejected（OBF-007 19、OBF-008 76），另 45 次 repeat hit。没有 failed 或运行语义不一致；所有成功混淆的 stdout/stderr/exit 与 plain 差分为零。

唯一首次构建跨平台差异是 method O0 BCF：Windows 成功，Linux OBF-007。Linux 原始 report 的 xiao.table.0.fields 显示 budget_limited=true、transformations=10；Windows 对应为 false、11。整体诊断 IR 比分别约 27.14×/26.08×，不能将此项误称整体超过 50×。这是逐函数 pass 预算拒绝，未改限额。

完整矩阵为 5 类语料（control、denied、error、含取模/加法/分支/迭代循环的 arithmetic-iterator、表方法调用 method）× O0–O3 × 8 种 pass 子集，每平台 160 个首次构建。每个混淆成功项另做重复构建，要求 cache hit、EXE SHA 相同。每个 plain 必须运行成功/预期负例退出，O1–O3 的运行字节与 O0 一致；混淆构建与同 O plain 的 stdout/stderr/exit 逐字一致。所有选中 pass 都必须在内嵌计数报告实际 transformations>0；失败/拒绝的旧输出、无新 IR、无新成功缓存断言必须通过。

入口 [probe-semantics.py](probe-semantics.py) 使用实际 TypeScript CLI，隔离工作区/缓存，不用协议或独立 opt 成功替代 CLI。脚本支持 `--resume`，先校验 core/runtime/manifest SHA 相同；`run-followups.py` 只在 Windows 全矩阵完成后启动 Windows 最小语料补测，再依次启动 WSL 全矩阵和调查，不并行 Windows/WSL 构建。使用 1C 已验证的固定核心、SDK、插件、Runtime；核心与 manifest 摘要记录在每个平台 summary，不冒称新编译了产品代码。

## 回执

- [Windows 完整矩阵](windows-full/README.md)：原始 [summary](windows-full/summary.json)，每行独立目录保存 CLI/运行日志、record.json、成功身份、计数及内部 staging 的 gzip。
- [Windows 最小语料](windows-minimal/README.md)、[WSL 完整矩阵](linux-full/README.md)、[WSL 最小语料](linux-minimal/README.md)、[WSL 初始调查](linux-investigation/README.md) 均已完成；执行进度见 [execution.json](execution.json)。最小调查每平台 12 个首次构建（7 success、5 rejected），另 3 次 repeat hit。
- [Windows 初始调查](windows-investigation/README.md)：布尔取反函数、普通 while 算术、表方法均有真实 plain 输出；SUB 和三 pass 遇到 OBF-008，保留原始尝试。
- HTTP 仅引用 [Windows 1C](../r4/windows-http-1c/README.md)、[WSL 1C](../r4/linux-http-1c/README.md) 的真实 plain/O0 FLA 闭环，不重复 HTTP 大矩阵。TLS/取消/drain 留给 23C-2B。

## SUB 适用条件与初步发现

[sub-static-analysis.json](sub-static-analysis.json) 保存本地固定插件源码/后端代码的 SHA、行号摘录和分析。SUB 只选整数 add/sub/and/or/xor；带 nsw/nuw 的 add/sub、双常量表达式等被排除。动态 lowering 的普通算术和 `return not flag` 调 Runtime，不产生这些候选，因此更换源码表面运算符不能保证 SUB 生效。`for` 迭代器推进会生成直接 `add i64`。

Windows 已实测 arithmetic-iterator O0：SUB 计数 1、plain 与混淆运行同为 `13\n`，重复 cache hit 且 EXE 摘要相同。更小的 `for value in [1]: print(value)`（实际缩进源码见 sources/sub-iterator.xiao）也成功，SUB=1、输出 `1\n`。条件取反语句同样 SUB=1；函数内 return not 的样本则没有 eligible sites。O0 迭代器优化后 IR 为 `add i64`；O1 变为 `add nuw i64`，SUB 因其 poison-sensitive 标志被过滤，真实 OBF-008。不能把单次 O0 成功推广到 O1–O3。

macOS 的旧样本 SUB 0 生效与此结构限制相符，但这是固定源码与本地 IR 的推断：本机不执行 macOS，不能证明相同新语料在 Apple LLVM 的优化/指令结构完全相同，需新 macOS 实际 CLI 验证。

WSL 同样实测单元素迭代器、算术迭代器、条件语句的 SUB=1、逐字输出相等及 repeat hit。最小成功源为两行 sources/sub-iterator.xiao，输出 `1\n`；保留了不成功的 sub-minimal.xiao，名称是早期候选而非成功声明。Linux [machine-code-comparison.json](linux-minimal/machine-code-comparison.json) 中 xiao_entry 指令数为 209→214（单元素）、531→536（算术），归一化摘要均不同。

## 三 pass、IR 与机器码边界

暂定 50×/64MiB/300s/1GiB 限额不变。Windows arithmetic-iterator O0 的 BCF+FLA 和三 pass 被 OBF-007 拒绝；三 pass 最后观测的 obfuscated.ll/input.ll 字节比约 78.14×。它是内部只读轮询观察，可能与写入竞争，也未加隔离的 startup，不能当作产品精确最终 ratio 或成功 IR。零生效检查可能先于增长检查：初始非迭代器语料即使观测到 >50× 也以真实 OBF-008 报告，不能擅自重分类为 OBF-007。

每 case 的 `staging_snapshots` 保存原始大小/SHA 和 gzip；成功身份中 source_ir/final_ir SHA 和逐函数计数是更强的正式读回。plain.ll 是 plain CLI 合法辅助输出；拒绝时 no_new_ir 指正式输出位置，不包含这些诊断观察副本。最小/算术 O0 补测在有 llvm-objdump 时保存对象或 EXE 反汇编 gzip 及摘要/大小；完整 EXE 包含 Runtime/身份差异，不能仅凭整文件不同代替 SUB 生效计数。Windows [machine-code-comparison.json](windows-minimal/machine-code-comparison.json) 对 plain CLI IR 独立生成诊断对象、和实际混淆 CLI 捕获对象只比较 xiao_entry：单元素迭代器 227→232 条指令，算术迭代器 585→590 条，归一化指令 SHA 均改变；这不是另一次 CLI 成功证据。

23C-3 应以这些拒绝语料做 5 次冷构建、最终 IR 与各进程峰值/RSS/耗时采样，评估 BCF→FLA 放大及 poison 标志适用范围；本批不提高阈值、不关闭效果检查，也不把 1 次测量写成性能验收。

最终三 pass 没有成功项：完整矩阵每平台 20 次三 pass 均拒绝，另最小补测各 4 次三 pass 也均 OBF-007。O0 最小补测最后观测 IR 比（Windows/WSL）为单元素 93.37×/99.46×、算术 78.14×/83.55×、条件 59.25×/64.95×、纯布尔循环 113.12×/110.25×。算术 O0 诊断报告已记录 SUB=1、BCF=63、FLA=2，但增长/预算门槛阻止发布；不能把内部报告三 pass 运行过当作原生教程三 pass 成功。该目标仍未满足，应列入 23C-3 的性能/阈值议题，macOS 也待新样本实测。

探针脚本 Python 编译与逐格审计已通过。未覆盖旧 23B/23C-0 原始证据。Windows 为减少继承 MSYS PATH 的进程开销做过一次保存进度后续跑，未完成行另存 windows-environment-restart.json，未冒称系统 kill/断电；核心/材料/限额不变。清理清单 windows-cleanup.json、linux-cleanup.json 记录约 255MB/1.336GB 的逐文件可再生成 EXE/缓存副本删除，原始日志、身份、IR/对象观察、摘要和原核心/SDK/Runtime 均保留。

未覆盖：macOS 本批完整矩阵与 SUB/三 pass 新语料，HTTP TLS/证书负例/取消/close/drain 竞争、资源归零、生命周期/宿主副作用负例全类别、5 次性能/阈值审批、精确 kill/断电。三 pass 是否有任何真实成功最终以完整回执为准。
