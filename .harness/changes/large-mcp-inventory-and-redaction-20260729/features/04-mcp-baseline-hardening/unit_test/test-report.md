# Test Report

- 全量 `cargo test`：29 passed，0 failed，1 ignored。
- ignored production smoke：1 passed。
- 真机：2 MCP assets、2 occurrences、0 conflict、0 finding。
- 性能：首次 103 ms，增量 43 ms，记录 duration 36 ms。
- 只读：扫描前后已发现目标 length/mtime/readonly 完全相同。
