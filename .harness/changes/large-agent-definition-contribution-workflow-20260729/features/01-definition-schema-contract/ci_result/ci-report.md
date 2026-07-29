# CI Report

| 命令 | 结果 |
| --- | --- |
| schema/catalog JSON parse 与 version alignment | passed |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | passed |
| focused `definition_catalog` tests | 5 passed |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | passed |

首轮失败：fmt 尚未应用；`thiserror` 将字段名 `source` 解释为错误 source。
修复：执行 Rust formatter，并把安全索引字段更名为 `source_index`。重跑后全部通过。

结论：passed。
