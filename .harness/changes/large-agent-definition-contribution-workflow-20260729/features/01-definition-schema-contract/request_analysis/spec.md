# Definition Schema Contract Spec

## 目标与价值

为 Agent Definition 建立版本化结构和安全语义合同，使无效或危险声明在 Catalog
加载边界被拒绝，而不是进入发现流程后才失败。

## 范围

- 为 schema version 1 提供机器可读 JSON Schema。
- 为 `AgentDefinitionCatalog` 增加可测试的 JSON 加载与语义校验入口。
- 校验 schema version、非空唯一 ID、名称、命令候选、证据、资产路径和兼容性来源。
- 保持内置四 Agent 的运行时行为不变。

## Out of Scope

- contributor CLI、文档、增加 Agent、运行时插件或 schema version 迁移。

## 假设与数据状态

- Rust 反序列化继续使用 `deny_unknown_fields` 负责结构闭集。
- ID 使用小写 kebab-case；命令候选仅允许文件名，不允许路径或 shell 片段。
- 用户资产路径只能以允许的用户环境变量为根；项目资产路径必须是安全相对路径。
- compatibility source 必须是无凭据、无 query/fragment 的 HTTPS URL。

## 验收标准

1. 当前 `agents.json` 通过结构与语义校验，四个 Agent 顺序和行为不变。
2. 非 `schemaVersion: 1`、空 Catalog、重复/非法 ID 或空名称被拒绝。
3. 带路径分隔符或 shell 控制字符的命令候选被拒绝。
4. 绝对路径、父级穿越、错误 scope/root 组合和控制字符路径被拒绝。
5. 非 HTTPS、带 userinfo/query/fragment 的 compatibility source 被拒绝。
6. 错误包含字段上下文但不回显可能的秘密值。

## 验证

Rust `definition_catalog` focused tests、`cargo fmt --check`、Clippy。

## 风险

语义规则过严可能拒绝未来合法 Agent；规则必须只编码当前安全不变量，并为未来
schema version 留出显式演进路径。
