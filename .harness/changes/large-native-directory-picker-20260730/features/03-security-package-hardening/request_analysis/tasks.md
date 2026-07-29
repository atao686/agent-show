# Security and Package Hardening Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 固定 Rust-only dialog 权限/依赖审计 | `scripts/release-audit.mjs` | AC1、AC2 | Feature 01-02 |
| T2 | 更新 README/wiki/sources 与人工步骤 | docs/wiki/Harness | AC5 | T1 |
| T3 | 执行全量 gates 与验收机 smoke | npm/Rust | AC3 | T1-T2 |
| T4 | 生成 NSIS、运行 packaged probe 并记录 hash/资源 | bundle/probe/evidence | AC4、AC5 | T3 |
| T5 | 完成 review、delivery 和工单状态回写 | Harness/issue 10 | AC1-AC5 | T4 |
