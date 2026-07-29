# Spec

## 目标

让理论 Compatibility 来自可验证、声明式的 Agent Definition，而非前端或路径推断。

## 范围

- 定义 Skill `skill-md` 与 MCP transport 的 `supported` / `unsupported` / 未声明状态。
- Catalog 解析、访问器、内置定义与 schema tests。
- 记录每项内置声明的官方来源。

## Out of Scope

- 关系矩阵 DTO、UI、运行探测和用户自定义定义。

## 假设与数据

- 首版 Skill 只有 `skill-md` 格式。
- MCP transport 使用现有 `stdio`、`streamable-http`、`sse`、`unknown`。
- 未声明不得自动变成不支持。

## Acceptance

1. Catalog 能区分显式支持、显式不支持和未声明。
2. 四个内置 Agent 定义通过 deny-unknown-fields 与完整性测试。
3. Definition 路径本身不参与兼容性推导。
4. 无执行、联网或秘密数据进入定义。

## 验证

Rust catalog unit/integration tests、fmt、Clippy。

## 风险

外部 Agent 文档会变化；声明必须带来源并保持保守。
