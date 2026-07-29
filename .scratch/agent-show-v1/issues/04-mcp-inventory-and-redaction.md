# 04 — MCP 资产与后端脱敏

Status: ready-for-agent

## Outcome

发现 MCP Server 配置关系，并确保只有 Rust 后端生成的 Sanitized Summary 能进入前端和 SQLite。

## Scope

- 支持内置定义声明的 MCP 配置位置与 transport。
- 隐藏环境变量值。
- 删除 URL userinfo、query、fragment。
- 删除 secret-like arguments 与原始配置。
- Logical Asset、Asset Occurrence、Visibility 与 Static Validity。

## Acceptance

- secret canary 不出现在 DTO、日志或 SQLite。
- 环境变量名称可见、值不可见。
- MCP 不被启动、连接或探测。
- 同名冲突与可靠合并规则和 Skill 一致。

## Dependencies

- 01
- 02
