# MCP 配置实例发现 Tasks

| ID | 任务 | 涉及模块 | 验证 / 验收映射 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 增加环境、location resolution 与 occurrence 发现 | `mcp.rs`, `lib.rs` | AC1、AC2、AC4 | completed |
| T2 | 支持 Claude 显式项目嵌套配置并隔离失败 | `mcp.rs` | AC3、AC6 | completed |
| T3 | 增加仅含安全摘要的文件缓存和元数据复用 | `mcp.rs` | AC5 | completed |
| T4 | 增加只读、no-CWD、去重和错误隔离集成测试 | `src-tauri/tests/mcp_discovery.rs` | AC1-AC6 | completed |

依赖顺序：Feature 01 → T1/T2 → T3/T4。
