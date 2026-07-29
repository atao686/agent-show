# Coding Report

## 目标

在 Catalog 进入发现引擎前拒绝结构错误、重复身份、危险路径、命令片段和不安全来源。

## 变更文件

- `src-tauri/definitions/agent-definition.schema.json`
- `src-tauri/src/lib.rs`
- `src-tauri/tests/definition_catalog.rs`

## 实现与范围纪律

`AgentDefinitionCatalog::from_json` 复用现有 serde 类型并增加语义校验；错误只报告
Agent/字段索引，不回显输入值。JSON Schema 与 Rust 校验共享 version 1 合同。
未新增依赖、Agent、扫描位置、网络行为、SQLite/Tauri/UI 变更。

## 替代方案

未引入第三方 JSON Schema runtime；Rust 继续作为权威加载边界，减少供应链和双重运行时
解释。Schema 提供结构合同，无法可靠表达的 scope/path 组合由 Rust 校验。

## 风险

未来合法路径或能力来源可能需要 schema version 演进；当前只固化已批准的 Windows
只读安全不变量。

## 验证

focused tests 5 passed；fmt、Clippy、schema/catalog JSON parse/version alignment passed。
