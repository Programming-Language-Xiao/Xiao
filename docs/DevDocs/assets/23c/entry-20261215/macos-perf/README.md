# 23C-3C macOS 128×五次冷构建/RSS入口

本批仅探针、ollvm-probe.yml、finalize和文档，未改产品/Runtime/ABI/清单或128×/64MiB/300s/单编译器1GiB限额，不commit/push/发布。本机没有macOS构建或性能结果；中枢commit/push后手动dispatch当前分支，实际run/attempt/checkout SHA与artifact才是新证据。

## 30次实际CLI

[probe-macos-perf.py](probe-macos-perf.py)复用并复制三份源码至本目录sources：condition-no-else、sub-iterator、arithmetic-iterator。每源O0 plain和三pass各5次，共6格/30次；不依赖工作树外源路径。每次独立work目录、空产品缓存、XIAO_HOME，调用实际Bun CLI build --json，三pass flags为-fla -bcf -sub --obf-seed 1，正式身份顺序仍sub/bcf/fla。

plain exit0、stdout分别1/1/13加换行、stderr空；五次都检查，不以第一轮成功代替其它轮。三pass必须逐字运行相等、正式内嵌预算策略与tools.budget均为23c-128x-64MiB-300s-1GiB-v1、三pass各transformations>0、cache_hit=false。每个成功项保留EXE大小/SHA，plain保存plain.ll。混淆只读观察staging input/obfuscated/embedded/report/backend.o，原字节大小/SHA和gzip另存；canonical obfuscated+隔离main重建final SHA和input SHA必须匹配正式内嵌身份，才接纳IR≤128×且≤67108864字节。观察漏掉文件或partial导致SHA不符也使步骤失败，不填造IR数据。对象未捕获为null，不当0。

任何失败/拒绝不重试，不覆盖旧记录；实际code/stage/响应和保护断言保存。拒绝必须旧EXE不变、无新正式IR/成功缓存；性能主集合要求全部成功，因此即使OBF-007保护拒绝正常，perf_complete也为false、步骤失败。每case先保存running记录，结束保存record和partial汇总。SIGTERM/中断/380秒外层超时杀进程组并保存partial；SIGKILL/runner失联只能保留最后checkpoint，不能保证写入最终日志或time文件。既有always finalize/upload保留可得现场。

## time(1)单位校准

真实模式仅Darwin可执行。先在同一runner用Python分配0/64/128MiB、逐4096字节触页并持有，分别通过/usr/bin/time -l -o calibration-*-time-l.txt运行。保留夹具、原始输出、sw_vers、time二进制SHA与Python/host信息；从相对baseline的maxresident增量同时推断bytes或KiB，两个增量均须落在分配量65%–150%且唯一/相同scale，否则失败。不能直接将macOS历史单位常识作为本轮事实，校准不明确不得继续。

每次真正构建都由/usr/bin/time -l -o time-l.txt包裹，保留全部wall/user/sys/maxresident/pagefault/io等原文；解析后的字段和经校准的maxresident_bytes存record。time maxresident可能聚合子命令使用情况，绝不称它是所有子进程同时RSS或单编译器1GiB证明。外层perf_counter墙钟从time wrapper启动至退出，包含CLI/工具发现/身份库存/后端链接；与产品内部300秒deadline不是同一起点。探针额外要求外层wall和time real也≤300秒，超出记性能失败，不将其错误重分类为产品拒绝。每次380秒硬等待仅为收割兜底，不改变产品预算。

## 独立RSS采样与误差

用/bin/ps -axo pid=,ppid=,rss=,lstart=,comm=请求50ms间隔；RSS按ps文档KiB乘1024，与time单位校准分开。跟踪time根、实际Bun PID及其后代，按PID+启动时间（ps秒级精度）识别；排除PID复用后不匹配的旧子进程，但同秒复用和极短孤儿仍是限制。采样器位于父Python进程，ps进程不在目标time/Bun树；捕获/观察线程仍会扰动CPU/IO。原始rss-samples.jsonl.gz保存每次真实时间、PID/parent/start/command、resident bytes和同一时刻tree sum；record保留各PID峰值、Bun进程、实际最大间隔及错误。没有采到Bun/任何样本或观测到单PID>1GiB则失败。

插件在opt地址空间，不能拆分独立plugin RSS。树sum包含共享页重复，不与单编译器硬限混同；短命clang/linker可能漏采，未观察到不是0。ps启动成本使真实间隔通常大于50ms，采样值是下界而非瞬时峰值证明。运行时只验证语义，未测运行RSS或warm吞吐。产品缓存冷、OS页缓存未清，不声称磁盘冷；未固定频率/温度/后台负载。plain --emit-llvm额外IO与snapshot IO为比较混杂。

## workflow、时间预算与verdict

product-arm64在semantics之后、real-opt-faults之前新增独立步骤，timeout-minutes=55，仍保持job120分钟和CARGO_BUILD_JOBS=2；其它步骤不改。30次不缩减，按近期macOS约40分钟原job加55分钟性能窗口约95分钟规划，但不是时限保证，平台排队/准备/优化成本可使job提前结束，届时partial必须如实失败。finalize/upload应保留余量，后续若实测不足再由中枢评估拆job，本批不擅自减次数。

输出顶层$OBF_RECEIPT/perf-128.json及macos-perf.stdout/stderr.log，逐次time/RSS/IR/identity等在$OBF_RECEIPT/macos-perf/。汇总含30条records、complete、host、core/runtime/manifest及清单文件摘要、每格状态/耗时/IR/体积/RSS min/median/max、方法和未覆盖。complete仅在30条全成功时true。原始拒绝行和失败不会从统计移除。

finalize新增可选--require-perf、perf_complete/perf_required，旧product/http/semantics/fault字段含义不变。旧调用不要求perf；product-arm64要求--require-http --require-semantics --require-perf，macos-arm64不要求。任一必需摘要缺失/partial使all_required_probes_complete=false，release_ready一直false。

本地Windows self-check通过ps/time解析、PID复用、bytes/KiB推断和不明确校准拒绝；WSL self-check还实际采受控Python进程。均不等同Darwin time实测；checks/记录11个verdict fixture、旧initialize及YAML/workflow合同、actionlint/Python检查。macOS真实校准、ps列格式、30次总耗时/RSS/IR观察完整性、对抗深CFG和64MiB真实拒绝仍待真机证据；不据本地合同关闭批准pending或授权发布。
