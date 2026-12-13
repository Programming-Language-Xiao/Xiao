# 候选与许可证初筛

所有“支持”均区分上游声明与本地证据。GitHub API 元数据在 upstream/*.json；API 的 NOASSERTION 不能替代许可证原文。未将 GPL 或未知许可源码加入产品。

| 候选 | 版本/维护 | 许可与裁定 | Windows / Linux / macOS | ABI / FLA BCF SUB |
|---|---|---|---|---|
| [xollvm](https://github.com/und3ath/xollvm) | 固定 fd20aaf2f8a14097b16552c0f8d7422cbe6105f1，2026-12-11；README 声称 LLVM22/23，近期维护 | 原文 Apache-2.0 WITH LLVM-exception + legacy NCSA；允许隔离探针，逐文件来源/notice/公告未审完，不作产品许可签收 | Win MSVC23 配置跳过插件，无 DLL；Linux21.1.8 编译/加载成功；macOS 未执行，上游有 ARM64 插件 job | 新 PM，LLVM_PLUGIN_API_VERSION + C++ ABI；必须匹配完整 SDK/宿主/CRT/EH/RTTI/架构，不存在跨 major 兼容承诺。入口 obfuscation + obf-all，支持三 pass |
| [eshard/obfuscator-llvm](https://github.com/eshard/obfuscator-llvm) | API pushed_at 2026-10-14；新 PM 派生，上游 CMake 对 >=16 选 C++17，非 LLVM23 兼容证明 | 已归档 LICENSE-OBFUSCATOR.TXT：NCSA，需保留声明、二进制通知和不背书条款；逐文件未审 | 两次 git 获取失败（超时/connection reset），未构建；CMake 使用 -fno-rtti 等 GNU flags，MSVC 需适配；Linux/macOS 理论可试，均未验证 | flattening/bogus/substitution；旧 PassPlugin 头/API 与 LLVM23 迁移风险；不接受为已验证备用 |
| [原始 OLLVM](https://github.com/obfuscator-llvm/obfuscator) | 官方安装文档 llvm-4.0；API 最后推送 2023-10-20 | 典型 NCSA 派生但本次未取得该树许可原文；来源闭包未确认，拒绝纳入 | 历史 in-tree LLVM，不是 stock23 插件；三平台均不满足本批版本 | 旧 PM -fla/-bcf/-sub 不可直接传 stock opt |
| [Pluto](https://github.com/bluesadi/Pluto) | LLVM14.0.6，README 明示不再维护，API 推送 2024-11-21 | API 无 license，根 LICENSE.TXT 请求404；未确认逐文件许可，默认拒绝 | 需要整 LLVM 构建和 Z3；无23/MSVC/macOS 本次证据 | 旧 LLVM 树，不能视为 LLVM23 ABI |
| [YANSOllvm](https://github.com/emc2314/YANSOllvm) | llvm-21 分支；API 推送 2026-07-22 | GPL-3.0，默认拒绝；未下载构建其代码 | 不进入平台探针 | 新 PM 21 也不能视为23二进制兼容 |

原始 OLLVM/Pluto 不因同属 LLVM 自动继承一个可分发结论。xollvm 当前构建会编入远超三 pass 的 VM/AES/反调试相关源码，虽然本探针没有启用它们，仍增加供给审阅面；未来裁剪需另留补丁与回归证据。未完成安全公告系统扫描、维护者真实性验证、签名/来源认证、传递依赖和专利法律审阅，不能写“无公告/无风险”。

网络检索使用本会话可用 web 工具及 GitHub API；仓库指定优先浏览器工具本会话未发现对应连接能力，未额外安装全局浏览器栈。gstack/superpowers 非本会话已安装技能，本批不做产品开发，不额外引入技能依赖。
