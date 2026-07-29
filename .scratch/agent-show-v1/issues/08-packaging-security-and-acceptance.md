# 08 — 打包、安全与验收

Status: ready-for-agent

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
