# Definition Schema Contract Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 增加 version 1 JSON Schema | `src-tauri/definitions/agent-definition.schema.json` | AC1-AC5；schema 静态检查 | 无 |
| T2 | 暴露 Catalog JSON 加载并实现语义校验 | `src-tauri/src/lib.rs` | AC1-AC6；focused Rust tests | T1 |
| T3 | 增加有效与危险语义 table tests | `src-tauri/tests/definition_catalog.rs` | AC1-AC6 | T2 |
| T4 | 执行格式、focused tests 与 Clippy并记录证据 | Harness evidence | 所有命令 exit 0 | T1-T3 |
