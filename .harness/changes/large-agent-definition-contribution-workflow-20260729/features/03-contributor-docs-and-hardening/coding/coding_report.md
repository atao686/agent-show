# Coding Report

## 目标

让维护者和社区贡献者按仓库内权威合同新增 Agent，无需重新推断字段、安全和验证流程。

## 变更文件

- `docs/agent-definitions.md`
- `README.md`
- `.harness/rules/quality-gates.md`
- `wiki/project-overview.md`
- `wiki/sources-index.md`
- 工单 09 与当前 Harness change evidence

## 实现与范围纪律

贡献指南把 schema、Rust loader、fixtures 和 tests 作为权威来源，说明字段合同、贡献顺序
和评审清单。README/quality gates 暴露统一命令，wiki 只保存耐久结论和来源索引。
没有新增 Agent、GitHub Actions、网络探测、用户注册、Tauri 权限或发布动作。

## 替代方案

没有复制一份独立字段实现到文档工具；文档链接可执行代码和测试，减少漂移。没有创建
在线贡献门户或动态 Catalog，因为它们违反 V1 离线、随应用发布的产品决定。

## 风险

外部来源内容仍需人工评审；验证器只检查 URL 安全形态，不联网验证资料内容。

## 验证

文档权威路径全部存在；全量 Rust/npm gates、验收机 smoke 和 release audit passed。
