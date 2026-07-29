# Security and Package Hardening Spec

## 目标与价值

证明原生目录选择不会扩大 WebView 权限、引入后台行为或破坏现有离线安装包和深度发现
安全边界。

## 范围

- 扩展 release audit，固定 Rust-only dialog 边界。
- 更新 README/wiki/sources 与工单/Harness 证据。
- 运行 Definition、Rust、React、typecheck、build、fmt、Clippy、release audit。
- 重新生成 NSIS bundle 并执行 packaged process probe。
- 记录原生目录弹窗人工验证步骤和当前自动化限制。

## Out of Scope

- 运行安装器、签名、公开发布、自动化控制系统原生弹窗、其他平台发布。

## 假设

- packaged probe 验证启动、CPU/memory/TCP/退出，不自动与系统对话框交互。
- 原生弹窗人工步骤只要求打开、取消、多选后回到根列表；不会启动真实大目录扫描。

## 验收标准

1. release audit 确认 Rust dialog plugin 存在、npm dialog package 不存在。
2. capability 仍只含既有 `core:event:default`，无 `dialog:*` / `fs:*`。
3. 全量质量门禁和当前机器 quick-discovery smoke 无回归。
4. NSIS bundle 成功，packaged probe 的远程 TCP、idle CPU 和关闭退出继续通过。
5. 文档明确选择目录不等于授权后台扫描，且记录可重复人工弹窗步骤。

## 验证

静态审计、全量 gates、acceptance-machine、NSIS bundle、packaged probe、人工步骤文档。

## 风险

新增 plugin 会增加安装包少量体积和许可证集合；release audit 与 bundle hash/size 将记录
实际影响。原生弹窗视觉行为需要人在 Windows 桌面最终确认。
