# MCP 资产与后端脱敏

## 发现边界

MCP 配置位置来自 `src-tauri/definitions/agents.json`。快速发现只读取用户级位置；
项目级位置必须由调用方显式提供 project root，进程 CWD 不会被默认为项目。
Kimi 当前没有声明 MCP 位置，因此不会猜测；Gemini CLI 不在首版范围。

内置解析器支持：

- Claude Code：JSON `mcpServers`，以及显式项目 root 对应的
  `.claude.json` `projects.<root>.mcpServers`。
- Codex：TOML `[mcp_servers.<name>]`。
- OpenCode：JSON/JSONC 的 `mcp.servers` 和兼容 direct `mcp` map。

每个配置文件最多读取 1 MiB，不跟随配置文件符号链接/重解析目标。扫描不启动、
连接或探测 MCP，也不访问网络。

## Sanitized Summary

原始配置只存在于 Rust parser 的局部内存中。跨出解析边界的数据遵循：

- URL 删除 userinfo、query、fragment，保留安全 scheme/host/port/path。
- 环境变量和 Header 只保留名称，永不保留值。
- DTO 不返回任何原始参数值，只返回参数数量和脱敏数量。
- command 只保留 executable 文件名，不保留目录或嵌入的 shell arguments。
- parsing finding 使用固定安全说明，不包含 parser 原始错误或配置片段。

SQLite、Tauri DTO、增量缓存、错误和日志只能接收 Sanitized Summary。

## 身份与关系

MCP Logical Asset ID 基于脱敏规范化摘要的 SHA-256，材料包含规范化名称、
transport、安全 command/endpoint、参数安全结构、环境变量名和 Header 名。
名称本身不足以合并资产；同名异指纹保留为不同资产并标记 Name Conflict。

Asset Occurrence 保留安全配置路径、scope、project root 和 Static Validity；
Visibility 单独连接 Agent Runtime 与 occurrence。Agent 快照中的 `mcpCount` 和
`warningCount` 从持久化关系计算。

## 增量与验收

增量缓存只保存 Sanitized Summary、finding 和文件 size/mtime。配置变化后重新读取，
未变化时复用安全缓存。

2026-07-29 Windows 验收机基线：

- MCP Logical Assets：2
- MCP Occurrences：2
- Conflicted Assets：0
- 配置 findings：0
- 首次 production scan：103 ms
- 第二次 incremental scan：43 ms

数量只描述当前验收机，不是跨机器固定预期。
