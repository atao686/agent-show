# 测试报告

状态：PASS

- `cargo test --manifest-path src-tauri/Cargo.toml --test skill_snapshot`：4 passed。
- `cargo test --manifest-path src-tauri/Cargo.toml --test primary_scan_seam`：4 passed。

覆盖同指纹归并、同名异指纹冲突、无指纹冲突、Visibility、skillCount、
schema 和完整正文不落库。
