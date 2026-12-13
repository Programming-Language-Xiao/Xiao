# macOS ARM64：待中枢推送/手动执行

独立 `.github/workflows/ollvm-probe.yml` 仅 workflow_dispatch，permissions contents:read；未改maintenance/workspace-gates。runner macos-15，入口强制uname=arm64，Rust1.96.0、锁定Cargo依赖；Homebrew LLVM必须23.1.7 revision1及固定源包checksum，不符即失败。不是浮动版本自动通过。获取的formula/bottle、依赖版本完整归档，源码构建备选沿用FIX/platforms.md固定LLVM23.1.7源包及SHA256。

prepare-macos.sh验证xollvm固定commit/tree及每个Git blob摘要，保存许可证后应用固定CMake补丁，按SDK实际RTTI选择-fno-rtti，clang/opt/插件使用同一SDK。记录runner、Xcode、SDK、uname、brew、CMakeCache、otool依赖、签名/quarantine诊断。未执行codesign签发或系统授权修改。单纯有文件/成功上传artifact不构成加载通过。

run-host.sh调用未修改的核心协议生成macOS真实控制流/能力拒绝/除零IR，链接本机release Runtime；运行96行真实、32行最小、32行低Runtime有效性矩阵，每行5次运行。能力负例stdout空且026，除零013退出3；完整stderr逐字节比较。任一构建/golden失败停止，所有矩阵必须由finalize.py逐行通过才job成功。诊断postopt运行与实际管线分开，不进入产品。

当前没有macOS主机，也没有此新增工作流的远程run，**状态未执行**。本会话不commit/push，不dispatch不存在于远端的工作流。中枢操作：推送本目录及workflow后，在Actions选择`OLLVM 23 isolated macOS probe`，明确选择同一分支，Run workflow。可用`gh workflow run ollvm-probe.yml --ref <分支>`；必须由中枢执行，本文不代表已经执行。

下载 `ollvm23-macos-arm64-<run_id>-<attempt>` artifact到外部临时目录，校验sha256.json；把小日志和摘要回填本目录macos/，保持SDK/对象/EXE在仓库外。回填同时登记run URL、job结论、attempt、GITHUB_SHA/REF、ImageVersion、Xcode/SDK、三套矩阵summary、缺插件失败记录、工具/插件/Runtime摘要、逐pass effectiveness、失败尝试。失败记录不能删去或改写成通过；修复探针须另一次run/attempt。

当前待回填：run_url=null，job_conclusion=not-run，macos_actual_semantics=false。TLS、HTTP及取消/关闭不在macOS此初始CI覆盖内，不能从Linux结果外推。
