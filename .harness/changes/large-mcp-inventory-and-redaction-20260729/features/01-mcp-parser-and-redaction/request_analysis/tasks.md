# MCP 配置解析与强制脱敏 Tasks

| ID | 任务 | 涉及模块 | 验证 / 验收映射 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 定义 Sanitized Summary、transport、finding 和安全指纹契约 | `src-tauri/src/mcp.rs` | AC2-AC4；序列化 canary 扫描 | completed |
| T2 | 实现 Claude、Codex、OpenCode 解析适配器和 1 MiB 输入边界 | `mcp.rs`, `Cargo.toml` | AC1、AC5；方言 fixture tests | completed |
| T3 | 实现 URL/环境变量/Header/参数脱敏和规范化 | `mcp.rs` | AC2-AC4；table tests | completed |
| T4 | 验证无进程/网络/写入副作用并运行 focused gates | `src-tauri/src/mcp.rs` unit tests | AC6；测试与静态审查 | completed |

依赖顺序：T1 → T2/T3 → T4。
