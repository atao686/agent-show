# Test Report

- `cargo test --manifest-path src-tauri/Cargo.toml --test mcp_snapshot`
- 3 passed，0 failed。
- `cargo test --manifest-path src-tauri/Cargo.toml --test primary_scan_seam`
- 4 passed，0 failed。
- 覆盖归并、冲突、visibility、统计、DTO/SQLite/cache canary 和 legacy seam。
