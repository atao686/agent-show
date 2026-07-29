# MCP 身份、快照与安全 DTO Tasks

| ID | 任务 | 涉及模块 | 验证 / 验收映射 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 增加 MCP schema 与事务快照写入 | `lib.rs` | AC2、AC5 | completed |
| T2 | 实现指纹归并、同名冲突、visibility 与统计 | `lib.rs` | AC1、AC3 | completed |
| T3 | 增加 inventory DTO、repository query 和 Tauri command | `lib.rs`, `desktop.rs` | AC4、AC6 | completed |
| T4 | 增加 identity/snapshot/canary 集成测试 | `src-tauri/tests/mcp_snapshot.rs` | AC1-AC6 | completed |

依赖顺序：Feature 02 → T1/T2 → T3/T4。
