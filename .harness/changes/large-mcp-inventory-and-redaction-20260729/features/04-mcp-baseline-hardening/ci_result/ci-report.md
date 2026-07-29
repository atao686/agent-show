# CI Report

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo test` | 29 passed，1 ignored |
| `cargo build` | exit 0 |
| `npm.cmd run check` | exit 0 |
| `npm.cmd test` | 4 passed |
| `npm.cmd run build` | exit 0 |
| `npm.cmd run tauri build -- --debug --no-bundle` | exit 0 |

Repair：最终 Clippy 首次因冗余 struct update 失败；删除该表达式后重跑通过。
