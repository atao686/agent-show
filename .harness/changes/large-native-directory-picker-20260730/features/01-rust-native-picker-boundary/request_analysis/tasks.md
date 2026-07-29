# Rust Native Picker Boundary Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 添加并锁定官方 Rust dialog plugin | `src-tauri/Cargo.toml`、`Cargo.lock` | AC1、AC5；Cargo build | 无 |
| T2 | 初始化插件并实现/注册 picker command | `src-tauri/src/desktop.rs` | AC1-AC4；compile/tests | T1 |
| T3 | 增加路径转换与安全错误 focused tests | Rust tests/module tests | AC2-AC4 | T2 |
| T4 | 审计 capability/npm 并记录证据 | capability/package/evidence | AC5 | T1-T3 |
