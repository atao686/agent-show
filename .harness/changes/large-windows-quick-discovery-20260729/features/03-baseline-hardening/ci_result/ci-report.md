# CI 报告

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| Acceptance production smoke | PASS | 1 passed, 45/24 ms |
| Cargo tests | PASS | 7 passed, 1 intentional ignored |
| Cargo fmt | PASS | exit 0 |
| Cargo Clippy | PASS | `-D warnings` |
| Cargo build | PASS | exit 0 |
| Vitest | PASS | 3 passed |
| TypeScript check | PASS | exit 0 |
| Vite build | PASS | 33 modules |
| Tauri info | PASS | Rust/Cargo/MSVC/WebView2 detected |
| Tauri debug no-bundle | PASS | `src-tauri/target/debug/agent-show.exe` |
| Diff check | PASS | exit 0 |

## 修复历史

首次无显式 Rust 环境的 `tauri info` 只完成前端工具检查并报告 rustc/cargo
缺失；设置验收机 `RUSTUP_HOME/CARGO_HOME/PATH` 后重跑全绿并完成桌面构建。

## 结论

PASS
