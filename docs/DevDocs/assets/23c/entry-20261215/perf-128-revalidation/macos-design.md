# macOS 128×五次冷构建/RSS步骤设计（本批不改workflow、不dispatch）

已有run49457157655只证明O0新语料的语义/计数/cache及HTTP；不证明macOS五次冷构建或RSS。拟在product-arm64现有语义步骤后、fault/finalize前增加独立串行性能步骤，或在当前120分钟job余量不足时新增独立手动性能job，仍必须串行needs避免macOS容量/内存竞争。此为设计，尚未实施。

最小主集合：condition-no-else、sub-iterator、arithmetic-iterator各plain和三pass，6格×5次=30次；若有余量加condition的FLA/BCF/SUB/BCF+FLA四格×5次，最多50次。每次独立OBF_WORK/perf/<case>/<trial>，产品缓存不得存在，XIAO_HOME独立；固定当前core/SDK/plugin/runtime/macos manifest SHA。不清OS页缓存，不声称机器冷。每格五条原始记录必须保留拒绝/失败；不自动重试覆盖样本。

外层使用`/usr/bin/time -l -o receipt/<case>/time-l.txt bun ... build ...`，保存wall/user/sys/maxresident/pagefault/io原文。Darwin time最大RSS单位按runner版本用受控分配夹具校准并保存版本/校准数据，不直接假定与Linux一致。time -l对整个命令的maxresident/子进程归属不能当作所有并行子进程同时RSS总和，需另采样。

进程采样可使用审核过的psutil Darwin后端或libproc/proc_pidinfo：从实际Bun PID跟踪后代PID和start time，每20ms轮询resident_size，保存单PID/role及同一时刻tree sum；记录实际采样间隔、权限错误/漏采和PID复用。opt含插件地址空间不可拆为独立plugin RSS；共享页在tree sum重复，不拿sum直接与单编译器1GiB比较。短命linker/clang缺失标not_observed，不填0。对run单独采时间（可选5次warm runtime），不和build混合。

IR观察沿用只读staging快照：input/optimized/obfuscated/embedded/report/backend.o保存gzip及原字节大小/SHA。canonical obfuscated+隔离main重建final SHA须和真实产物identity匹配才能称精确最终IR；拒绝未能匹配者标last_observed/partial，不把gzip大小当IR。实际CLI日志/运行stdout/stderr/exit、效果计数、miss、保护断言、object/EXE大小与SHA同本地格式；mach-o llvm-objdump用户入口机器码摘要单列。不得放宽128×/64MiB/300s/1GiB。

时间预算建议：用现有macOS一次三pass wall作为规划，不作保证。30次若每次60秒约30分钟，准备/插件构建/普通107矩阵/HTTP/56语义可能已占大半120分钟。应先记录现有job各step耗时；预留finalize/upload至少10分钟，perf步骤外层timeout约45分钟并逐case保存；超过预算标incomplete且job失败，禁止截短产品300秒门槛来宣称资源拒绝。若无法容纳，独立workflow_dispatch性能job重用固定准备而不复制普通全矩阵，设置足够job时限并经中枢批准；本批不改workflow。

artifact新增perf-128.json（records/complete/schema/host/material SHA/measurement method），每格五行及sample.jsonl.gz/time-l.txt/identity/IR摘要和汇总CSV。verdict单列perf_complete，不改变语义/HTTP/fault字段；release_ready仍false。深CFG/对抗样本及>128×/>64MiB搜索至少运行本地拒绝样本，任何额外API/系统库差异保留失败，不能改回按名链接或修改产品。
