# macOS ARM64：run49102044904通过并回填

## 最新有效结果

[run49102044904](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49102044904)，attempt1，head bf493771c0c35ea03aa52b37529da60f0014ea8d，中枢报告success。artifact名ollvm23-macos-arm64-49102044904-1，本地从中枢下载目录核验原manifest每个文件大小/SHA256并回填macos/；manifest摘要和工具/源码身份见macos-validation.json。真实96/96、最小32/32、effect32/32，failures=[]；各缺插件exit=1且零新IR/无后端调用；28个effect非空配置后端和后普通优化指令流均不同，语义一致。macOS HTTP/TLS/取消/关闭未跑。

下述422、run49101437958及“待重新dispatch”文字保留为当时历史，不代表最新状态。macOS实际有限语义已通过；产品来源许可、完整发布退出条件仍未签收。

## run 49101437958：Bash空数组修复

中枢反馈macOS run `49101437958` 在Prepare失败：`prepare-macos.sh: line 35: rtti[@]: unbound variable`。这是macOS Bash3.2在set -u下展开空数组的问题，未形成插件加载/语义通过证据。修复改为已初始化的标量`rtti_flag`和`${rtti_flag:+"$rtti_flag"}`：RTTI=YES时不传额外参数（也不传空字符串），RTTI=NO时精确传一个`-DCMAKE_CXX_FLAGS=-fno-rtti`参数。

本地validate-rtti.py直接提取实际配置片段，在`bash --posix`、`set -euo pipefail`下分别构造YES/NO，mock SDK查询和cmake，断言参数数值、无空参数及含空格路径保留；两分支通过，完整脚本POSIX-mode语法检查通过。actionlint1.7.12仍无诊断。原始结果见bash32-rtti-validation.json。本地shell不是macOS Bash3.2，不把本地验证等同于远端通过；中枢需推送后重新dispatch。

## dispatch 422 修复回执

中枢手动dispatch曾收到GitHub 422：`Unrecognized named-value: 'runner'`，原第18–20行路径定义被解析拒绝。本地旧文件实际位于job env；无论层级描述如何，该位置的runner表达式均已移除。该失败发生在workflow解析阶段，不是macOS构建或语义探针失败，也没有产生通过证据。

修复为首个`Initialize probe paths` shell step，以`$RUNNER_TEMP`生成FIX2_WORK/FIX2_TARGET/FIX2_RECEIPT并写入`$GITHUB_ENV`。后续prepare-macos.sh、run-host.sh、ci-finalize.py读取相同变量；Cargo step的env和upload-artifact路径沿用这些已初始化值。仍仅workflow_dispatch、contents:read，无产品变更。

actionlint 1.7.12对HEAD旧版复现runner上下文错误，对修复版退出0、无诊断。另实际执行初始化shell（临时路径含空格），核验三条GITHUB_ENV值准确。完整命令/诊断/版本/工具摘要见dispatch-422-validation.json。不是仅YAML解析检查。Go默认代理首次超时，随后取得官方release预编译actionlint完成校验，工具留在仓库外。

远端尚未重试：本会话不commit/push，中枢推送修复后须再次dispatch并回填结果。actionlint通过不能写成GitHub API已经不返回422，更不能写成macOS探针通过。

独立 `.github/workflows/ollvm-probe.yml` 仅 workflow_dispatch，permissions contents:read；未改maintenance/workspace-gates。runner macos-15，入口强制uname=arm64，Rust1.96.0、锁定Cargo依赖；Homebrew LLVM必须23.1.7 revision1及固定源包checksum，不符即失败。不是浮动版本自动通过。获取的formula/bottle、依赖版本完整归档，源码构建备选沿用FIX/platforms.md固定LLVM23.1.7源包及SHA256。

prepare-macos.sh验证xollvm固定commit/tree及每个Git blob摘要，保存许可证后应用固定CMake补丁，按SDK实际RTTI选择-fno-rtti，clang/opt/插件使用同一SDK。记录runner、Xcode、SDK、uname、brew、CMakeCache、otool依赖、签名/quarantine诊断。未执行codesign签发或系统授权修改。单纯有文件/成功上传artifact不构成加载通过。

run-host.sh调用未修改的核心协议生成macOS真实控制流/能力拒绝/除零IR，链接本机release Runtime；运行96行真实、32行最小、32行低Runtime有效性矩阵，每行5次运行。能力负例stdout空且026，除零013退出3；完整stderr逐字节比较。任一构建/golden失败停止，所有矩阵必须由finalize.py逐行通过才job成功。诊断postopt运行与实际管线分开，不进入产品。

本机没有macOS主机；中枢已反馈run `49101437958` 的Prepare失败，**状态为远端失败，完整探针尚未通过**。本会话不commit/push。中枢操作：推送修复后，在Actions选择`OLLVM 23 isolated macOS probe`，明确选择同一分支，Run workflow。可用`gh workflow run ollvm-probe.yml --ref <分支>`；必须由中枢执行，本文不代表修复已在远端运行。

下载 `ollvm23-macos-arm64-<run_id>-<attempt>` artifact到外部临时目录，校验sha256.json；把小日志和摘要回填本目录macos/，保持SDK/对象/EXE在仓库外。回填同时登记run URL、job结论、attempt、GITHUB_SHA/REF、ImageVersion、Xcode/SDK、三套矩阵summary、缺插件失败记录、工具/插件/Runtime摘要、逐pass effectiveness、失败尝试。失败记录不能删去或改写成通过；修复探针须另一次run/attempt。

历史失败run_id=49101437958的Prepare失败仍保留。当前有效run_id=49102044904，macos_actual_semantics=true仅指本次控制流/能力/除零有限矩阵；TLS、HTTP及取消/关闭不在macOS此初始CI覆盖内，不能从Linux结果外推。
