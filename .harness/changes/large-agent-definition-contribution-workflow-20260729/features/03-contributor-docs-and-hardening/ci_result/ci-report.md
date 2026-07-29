# CI Report

| 命令 | 结果 |
| --- | --- |
| `npm.cmd run definitions:check` | passed；schemaVersion=1 agents=4 |
| `npm.cmd test` | 18 passed |
| `npm.cmd run check` | passed |
| `npm.cmd run build` | passed |
| `npm.cmd run audit:release` | passed；222 npm / 437 Cargo licenses |
| `cargo fmt --check` | passed |
| `cargo test` | 50 passed / 1 ignored |
| acceptance-machine `--ignored` | 1 passed |
| `cargo clippy --all-targets -- -D warnings` | passed |
| `cargo build` | passed |
| documented path existence / `git diff --check` | passed |

结论：passed，无未修复失败。
