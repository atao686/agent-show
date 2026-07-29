# CI Verification

2026-07-29 本地门禁：

| 命令 | 结果 |
| --- | --- |
| `npm.cmd run check` | exit 0 |
| `npm.cmd test -- --run --reporter=dot` | exit 0，9 passed |
| `npm.cmd run build` | exit 0，40 modules transformed |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | exit 0 |
| `cargo test --manifest-path src-tauri/Cargo.toml` | exit 0，29 passed，1 ignored |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | exit 0 |
| `cargo build --manifest-path src-tauri/Cargo.toml` | exit 0 |
| `git diff --check` | exit 0 |

结论：required gates passed。
