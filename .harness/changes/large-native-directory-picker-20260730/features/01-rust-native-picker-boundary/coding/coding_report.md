# Coding Report

- `Cargo.toml`/`Cargo.lock`：加入并锁定 `tauri-plugin-dialog`。
- `desktop.rs`：插件初始化、`pick_deep_discovery_roots` command、阻塞线程隔离及安全错误。
- `gen/schemas/`：Tauri 生成的插件 permission schema；实际 capability 未授予这些权限。
