# RTTI/EH：not_run

本轮限定时间/内存收尾，未启动完整插件 C++ 重编与配套 manifest/core/加载测试。旧 rtti-off configure 成功，保留原始 rtti-off-configure.stdout.log / stderr.log；补存 CMakeCache 与 Ninja 进度。CMakeCache 中真实请求 -fno-rtti / LLVM_ENABLE_RTTI=OFF，但没有产出 Obfuscator.dll，不能声称加载成功或被拒绝。Ninja 日志只显示 AES stub 先行步骤，不能推断系统 kill/断电原因。

EH 变体未完成 configure/build/load；两项最终均 not_run，见 [status.json](status.json)。不把 configure 成功、声明 ABI 字符串或内存充足瞬时值当作真实 RTTI/EH 证据。原临时目录保留少量配置/进行中材料，未删除证据。未与 WSL 并行构建。
