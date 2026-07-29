# Spec

## 目标

由 Rust 为每个 Agent × logical asset 生成唯一、可追溯的四态关系。

## 范围

- `visible`、`compatible`、`incompatible`、`unknown` 领域结论。
- Skill format/MCP transport 映射、优先级和证据 DTO。
- Tauri 只读查询命令与 fixtures。

## Out of Scope

- 矩阵 UI、项目页面和持久化 Compatibility 结果。

## Acceptance

1. Visibility 存在时始终返回 `visible`。
2. 无 Visibility 时按 Definition 返回 compatible/incompatible/unknown。
3. 每个结论含 Agent、asset、asset kind、相关 occurrences 与声明依据。
4. 同名冲突资产保持独立；多 occurrence 不产生重复单元格。
5. 空快照返回空矩阵而非错误。

## 验证

Rust unit/integration tests 与 Tauri DTO serialization tests。

## 风险

逻辑资产身份、transport unknown 与冲突折叠。
