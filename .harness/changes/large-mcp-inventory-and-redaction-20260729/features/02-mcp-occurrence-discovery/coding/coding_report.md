# Coding Report

实现 `McpDiscoveryEnvironment`、声明位置展开、用户/显式项目 context、Claude
嵌套 project 匹配、配置级错误隔离和仅含安全摘要的元数据缓存。

变更局限于 `mcp.rs` 和 `tests/mcp_discovery.rs`。未读取 CWD、未猜测 Kimi
位置、未递归磁盘、未跟随配置 symlink，也未实现 SQLite 或 UI。
