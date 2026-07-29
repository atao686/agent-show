# 09 — Agent Definition 贡献工作流

Status: completed

## Outcome

让项目维护者和社区贡献者能够通过声明式数据、安全 fixture 和统一验证命令新增
Agent，而产品用户仍不需要注册 Agent 或维护 Definition。

## Scope

- 版本化、机器可读的 Agent Definition JSON Schema。
- Rust 结构与语义校验，包括唯一 ID、安全路径、候选命令和兼容性来源。
- 可独立运行的贡献者验证命令与正反例 fixture。
- 新增 Agent 的贡献文档、审查清单和质量门禁。

## Acceptance

- 当前四个内置 Agent Definition 通过结构与语义校验。
- 重复 ID、未知字段、危险路径、无效命令候选和不安全来源被明确拒绝。
- 贡献者可以通过一条仓库命令验证 Definition Catalog。
- 文档说明新增 Agent 的证据要求、fixture 合同和只读安全边界。
- 不新增 Agent，不引入运行时代码插件、在线目录或终端用户注册入口。

## Dependencies

- 01
- 02
- 03
- 04
- 06

## Comments

- 2026-07-29：用户确认落盘并连续实现；本工单不加入 Gemini CLI。
- 2026-07-29：已交付 version 1 JSON Schema、Rust 权威语义校验、
  `validate-definitions` CLI、1 个有效/4 个无效 fixtures、贡献指南和质量门禁。
- 全量验证：React 18 passed；Rust 50 passed / 1 ignored；显式验收机 1 passed；
  Definition、typecheck、build、fmt、Clippy 和 release audit 全部通过。
