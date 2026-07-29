# Coding Report

新增 `src-tauri/src/mcp.rs`，建立 parser-local 原始值与可公开 Sanitized Summary
之间的强制边界；加入 Claude、Codex、OpenCode 适配器及已授权依赖。

变更包括 `mcp.rs`、`Cargo.toml`、`Cargo.lock`、`lib.rs` 和为安全缓存补充 enum
反序列化的 `skills.rs`。未实现位置扫描、SQLite 或 UI；command 只保留
executable 名，所有参数值不进入公开结构。

4 个 unit tests 验证方言、1 MiB、URL、参数、command 和 canary。
