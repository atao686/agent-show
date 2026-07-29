# Code Review

## 结论

通过，无 `MUST FIX`。

## INFO

- 名称不作为唯一身份；安全指纹包含规范化名称和安全 transport 配置。
- SQLite 只写 safe DTO 字段，cache 使用 `SanitizedMcpServer` 序列化。
- `warningCount` 在 Skill warning 基础上增加 MCP invalid/warning 和 source finding。
