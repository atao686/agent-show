# Windows 快速发现

## 行为边界

快速发现只读取当前进程 PATH、Agent Definition 中的标准配置位置、文件元数据
和受限大小的可信 npm `package.json`。它不运行 Agent、不读取配置正文、不递归
扫描磁盘，也不联网。

## 数据流

`WindowsEnvironment` → `DiscoveryEvidence` → 确定性 Agent Presence State →
单事务 SQLite 扫描快照 → Tauri DTO → React 缓存首屏/后台刷新。

## 增量规则

可信包记录以路径、文件长度和修改时间作为缓存键；未变化时复用已脱敏的包名
与版本。任何快照替换失败都会回滚，保留最后一次完整快照。

## 验收机基线（2026-07-29）

| Agent Runtime | Presence State | 主要证据 |
| --- | --- | --- |
| Claude Code | `config-only` | `%USERPROFILE%\.claude` |
| Codex | `command-available` | `D:\dev\npm-global\codex.cmd`，版本 `0.145.0` |
| Kimi CLI | `command-available` | `D:\agent\kimi-code\bin\kimi.exe` |
| OpenCode | `not-found` | 无高置信度证据 |

首次完整 production smoke 为 45 ms，第二次增量 smoke 为 24 ms；扫描记录的
第二次证据发现耗时为 20 ms。该结果只代表当前验收机，不是跨设备性能保证。
