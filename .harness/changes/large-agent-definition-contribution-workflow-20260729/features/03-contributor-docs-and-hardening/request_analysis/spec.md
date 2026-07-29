# Contributor Docs and Hardening Spec

## 目标与价值

让维护者无需重新推断实现细节即可安全新增 Agent，并用全项目门禁证明贡献合同没有破坏
现有只读、离线产品行为。

## 范围

- 文档化 Definition 字段、证据要求、fixture、验证命令和审查清单。
- 说明新增 Agent 随应用发布，产品用户不注册 Definition。
- 更新 README、质量门禁、wiki 与 sources index。
- 执行 Definition、Rust、React、build、Clippy、format 和 release audit 全量回归。

## Out of Scope

- 新 Agent 示例提交、GitHub Actions、签名/发布、在线链接可用性探测。

## 假设

- 文档引用仓库内 schema、CLI 和测试作为权威来源。
- 外部证据 URL 由评审者核对内容；工具只检查安全 URL 形态，不联网。

## 验收标准

1. 文档给出新增 Definition、添加 fixture、运行验证和提交审查的完整顺序。
2. 文档明确禁止可执行代码、秘密、用户注册、联网探测和未经证据的能力声明。
3. README 与质量门禁包含 `definitions:check`。
4. wiki 与 sources index 记录 Definition 贡献合同和权威路径。
5. 全量项目门禁通过，现有四 Agent 快照与发行安全审计无回归。

## 验证

文档链接/命令检查、全量 Rust/npm gates、release audit。

## 风险

文档与实现漂移；以可执行命令和测试路径作为文档中的权威引用，并在质量门禁固定验证。
