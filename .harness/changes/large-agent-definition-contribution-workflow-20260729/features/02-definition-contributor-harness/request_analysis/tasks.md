# Definition Contributor Harness Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 实现只读 `validate-definitions` CLI | `src-tauri/src/bin/` | AC1-AC4；CLI tests | Feature 01 |
| T2 | 增加 contributor fixtures | `src-tauri/tests/fixtures/definitions/` | AC2、AC3、AC5 | T1 |
| T3 | 增加 CLI 集成测试与只读断言 | `src-tauri/tests/definition_contributor.rs` | AC1-AC5 | T1-T2 |
| T4 | 增加 `definitions:check` 并执行 smoke | `package.json` | AC1；exit 0 | T1 |
