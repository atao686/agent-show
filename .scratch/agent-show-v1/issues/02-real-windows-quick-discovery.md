# 02 — Windows 快速发现

Status: done

## Outcome

使用真实、只读的 Windows 证据源发现四个内置 Agent Runtime 的命令、安装记录和配置证据。

## Scope

- PATH 解析、多安装实例保留与当前命中标记。
- 标准配置位置、可信包记录和安全文件元数据。
- 五种 Agent Presence State 的确定性推导。
- 增量证据读取与扫描耗时记录。

## Acceptance

- 不启动 Agent 进程，不修改被扫描文件。
- 当前机器基线符合 Spec。
- 所有状态均可追溯至 Discovery Evidence。
- 正常快速发现约 3 秒完成。

## Dependencies

- 01

## Delivery

- Branch: `agent/windows-quick-discovery`
- Harness evidence:
  `.harness/changes/large-windows-quick-discovery-20260729/`
- Acceptance machine: first full path 45 ms, second incremental path 24 ms.
- Baseline: Claude Code `config-only`, Codex/Kimi CLI `command-available`,
  OpenCode `not-found`.
