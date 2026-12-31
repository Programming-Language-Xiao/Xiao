# 安全策略

## 私密报告安全漏洞

请不要在公开 Issue、Pull Request、讨论区或其他公开渠道提交安全漏洞，尤其是 0day 和尚未修复的漏洞。GitHub 普通 Issue 无法按单条设置为仅开发者可见，公开提交可能让漏洞细节立即暴露。

请使用 GitHub 的 **Security → Report a vulnerability** 入口提交私密报告。该入口使用私有 Security Advisory，内容只对报告者和仓库维护者可见。报告入口位于仓库的 Security 页面，Issue 模板选择器也提供了同一入口。

要让私密报告入口生效，仓库维护者需要在 **Settings → Code security** 中手动启用 **Private vulnerability reporting**。仓库文件不能代替这一设置，也不会自动修改仓库设置。

## 报告内容

请在私密渠道中尽量提供以下信息：

- 受影响的版本、分支或 Git 提交
- 安全影响、攻击条件和受影响范围
- 复现步骤或最小 PoC。PoC 只应通过私密报告渠道提交
- 受影响的平台、模块、配置或部署方式
- 已知的缓解措施和建议修复方向

维护者会在私密渠道中协调验证、修复和披露安排，并讨论合适的修复期望。项目尽力在合理时间内响应和确认，但不承诺未验证的固定响应时效。

## English summary

Do not disclose security vulnerabilities, 0days, or unfixed issues in public Issues, pull requests, discussions, or other public channels. A normal GitHub Issue cannot be made private on a per-issue basis.

Use **GitHub Security → Report a vulnerability** to submit a private Security Advisory. The report is visible only to the reporter and repository maintainers. Maintainers must manually enable **Private vulnerability reporting** under **Settings → Code security** before the entry can accept reports.

Include the affected version or commit, impact and scope, reproduction steps or a minimal PoC through the private channel, affected configurations, and a suggested fix when available. Maintainers will coordinate validation, remediation, and disclosure timing. We will make a reasonable effort to respond and acknowledge reports, without promising an unverified fixed response time.
