# 决策日志

## 2026-07-29：脱敏先于任何持久化或 DTO

Rust 解析层只向外返回 Sanitized Summary。原始配置内容、参数值、环境变量值、
Header 值和 URL 敏感部分不得跨越该边界。

## 2026-07-29：MCP 身份使用脱敏规范化摘要

名称不足以证明同一资产；身份指纹包含安全的 transport/命令标识/端点信息，
但不包含 secret。密钥轮换不应创建新 Logical Asset。

## 2026-07-29：参数展示采用保守策略

公开 DTO 不返回任何原始参数值，只返回参数数量和被判定为 secret-like 的数量。
这避免未来新增参数形态时因黑名单漏判把秘密暴露到前端或数据库。

## 2026-07-29：配置兼容范围

Claude 支持 `mcpServers`，Codex 支持 `[mcp_servers.<name>]`，OpenCode 同时支持
当前 `mcp.servers` 和旧式直接 `mcp` map。未知 transport 保留为静态 warning，
但不会尝试连接。
