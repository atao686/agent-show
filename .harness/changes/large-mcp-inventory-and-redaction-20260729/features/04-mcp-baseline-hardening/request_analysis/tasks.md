# MCP 基线加固 Tasks

| ID | 任务 | 涉及模块 | 验证 / 验收映射 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 接入 production quick discovery 和安全缓存 | `lib.rs`, `mcp.rs` | AC1、AC3 | completed |
| T2 | 扩展真实 Windows ignored smoke 的只读/性能/安全断言 | `tests/acceptance_machine.rs` | AC2-AC5 | completed |
| T3 | 运行并修复完整 Rust、React、Tauri 质量门禁 | 全项目 | AC4、AC5 | completed |
| T4 | 写回 durable MCP 知识与完整 Harness 证据 | `wiki/`, change artifacts | AC6 | completed |

依赖顺序：Feature 03 → T1/T2 → T3/T4。
