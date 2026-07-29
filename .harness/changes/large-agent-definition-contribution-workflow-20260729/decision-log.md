# 决策日志

## 2026-07-29：Rust 校验器是运行时权威边界

JSON Schema 用于机器可读结构合同和编辑器提示；Rust `AgentDefinitionCatalog`
加载与语义校验决定 Catalog 是否可进入产品。两者由测试保持一致。

## 2026-07-29：不新增 schema/CLI 依赖

使用现有 `serde`、`serde_json` 和标准库实现校验与命令，避免贡献工作流增加供应链
和运行时体积。

## 2026-07-29：Definition 仍随应用发布

Definition 不支持用户注册、动态导入、联网更新或可执行扩展。新增 Agent 必须经过
仓库审查、fixture 验证和应用发布。
