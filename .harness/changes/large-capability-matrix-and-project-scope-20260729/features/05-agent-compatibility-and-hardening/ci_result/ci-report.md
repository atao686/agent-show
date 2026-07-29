# CI Report

2026-07-29 本地门禁：

- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`：0
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`：0
- `cargo test --manifest-path src-tauri/Cargo.toml`：32 passed / 1 ignored
- `cargo build --manifest-path src-tauri/Cargo.toml`：0
- `npm.cmd run check`：0
- `npm.cmd test`：13 passed
- `npm.cmd run build`：0

结论：PASS。
