# Windows 快速发现变更摘要

## 总体状态

delivered

## 当前功能

None

## 功能状态

| 功能 | 状态 | 验证 | 备注 |
| --- | --- | --- | --- |
| 01-windows-evidence-sources | delivered | Rust adapter tests、Clippy、format | 只读证据基础 |
| 02-snapshot-integration | delivered | Rust 7、React 3、build/Clippy | 快照与启动刷新 |
| 03-baseline-hardening | delivered | production smoke、Tauri build | 基线与最终验收 |

## 授权

用户已授权 Harness 采用、计划落盘和工单 02 连续实施。

## 决策

- 不执行 Agent 命令获取版本。
- Windows 证据适配器与平台无关领域/SQLite 边界隔离。
- 机器特定 production smoke 默认 ignored。

## Backlog 摘要

下一项为工单 03：Skill 资产、身份与预览。

## 风险

性能和安装基线只代表当前 Windows 验收机。

## 最终验收

- Baseline: Claude `config-only`, Codex/Kimi `command-available`, OpenCode `not-found`.
- Performance: 45 ms first wall, 24 ms incremental wall, 20 ms recorded discovery.
- Rust: 7 passed; React: 3 passed; Tauri debug no-bundle build passed.

## 下一步

提交并推送特性分支；不合并 main、不部署。
