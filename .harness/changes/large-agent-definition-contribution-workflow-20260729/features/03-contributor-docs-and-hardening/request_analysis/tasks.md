# Contributor Docs and Hardening Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 编写 Definition 贡献指南与安全清单 | `docs/agent-definitions.md` | AC1、AC2 | Feature 01-02 |
| T2 | 更新 README、quality gates、wiki 与 sources index | 文档/Harness rules | AC3、AC4 | T1 |
| T3 | 执行全量质量门禁并修复范围内回归 | Rust/npm/build/audit | AC5 | T1-T2 |
| T4 | 完成 review、delivery evidence 和状态回写 | Harness change / issue 09 | AC1-AC5 | T3 |
