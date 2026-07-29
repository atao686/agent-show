# 08 — 打包、安全与验收

Status: completed

## Outcome

形成可在当前 Windows 机器验收的离线安装包，并完成性能、隐私和许可证检查。

## Scope

- SQLite migrations 与缓存清理。
- 无网络权限/连接、无 updater、无 tray/background service。
- Apache-2.0 LICENSE 与适用 NOTICE。
- Windows 安装包和当前机器验收。
- 性能、大 fixture、离线和静态安全检查。

## Acceptance

- 离线环境下所有核心流程可用且无连接尝试。
- 关闭主窗口后进程退出。
- idle CPU 接近 0，idle memory 约不超过 150 MB。
- 当前机器四个 Agent 状态与 Spec 基线一致。
- 发布物包含许可证与本地 UI 资源。

## Dependencies

- 05
- 06
- 07

## Comments

- 2026-07-29：已交付自身缓存清理、migration regression、event-only capability、本地 CSP、LICENSE/NOTICE 和自动发行审计。
- 已生成 Windows NSIS 安装器；未运行安装器、未签名、未创建公开 Release。
- 当前机器基线通过：Claude Code config-only、Codex/Kimi command-available、OpenCode not-found；quick scan 79 ms/36 ms。
- packaged probe：宿主 working set 26.03 MiB、CPU 0.13%、remote TCP 0、主窗口关闭后 exit code 0。WebView2 进程树诊断为 395.62 MiB working-set 求和 / 198.04 MiB private bytes。
- 全量门禁：Rust 43 passed / 1 ignored；显式验收机 smoke 1 passed；React 18 passed；fmt、Clippy、typecheck、build、release audit 和 NSIS bundle 通过。
