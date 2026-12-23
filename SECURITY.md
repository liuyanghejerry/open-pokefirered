# 安全政策 / Security Policy

## 报告安全漏洞

如果你发现了安全漏洞（例如存档解析崩溃/内存安全问题、移动端 C ABI 问题、本地调试服务或 Studio 服务权限边界问题），请**不要**直接在公开 Issue 中披露可利用细节。

请通过 GitHub 的 **[Private Vulnerability Reporting](https://github.com/liuyanghejerry/open-pokefirered/security/advisories/new)** 私密提交报告（或联系仓库维护者），并尽量附上：

- 影响的平台、commit 或发布版本；
- 最小复现步骤或 PoC（不要包含私人密钥或受版权保护的 ROM）；
- 预期影响与可能的修复建议。

## 关于本地开发服务

- `debug-server`（Rust feature）和 FireRed Studio 本地预览服务仅设计用于**本机开发与自动化测试**，请勿将其端口直接暴露到公网。
- 正式发布构建与网页版默认不启用 `debug-server`。
