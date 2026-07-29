# Coding Report

`AgentDefinition` 现在以 optional 字段显式表达 `skill-md` 与三种 MCP transport 的
supported/unsupported；缺少声明仍为 unknown。内置定义引用官方文档，没有从路径推断。

变更：`src-tauri/src/lib.rs`、`src-tauri/definitions/agents.json`、
`src-tauri/tests/definition_catalog.rs`。

风险：Kimi 当前官方路径与既有 Definition 路径存在版本差异；不在本 Feature 顺带修改。
