# Spec

## 目标

按项目展示 direct 项目资产和 inherited 用户资产，并保持 scope 可追溯。

## 范围

- 从 Skill/MCP occurrence 的 `projectRoot` 提取规范化项目列表。
- 项目摘要、effective asset rows、direct/inherited 标识与来源详情。
- loading/error/empty、搜索和双语。

## Out of Scope

- 项目目录选择、手动注册、收藏、重命名和深度发现。

## Acceptance

1. 同一 Windows 路径大小写/分隔符差异归一为一个项目。
2. direct 只包含该 `projectRoot` 的项目 occurrence。
3. inherited 只包含 user occurrence，且仍标为 user scope。
4. 同一 logical asset 可说明 direct/inherited 来源，不静默覆盖。
5. 无项目时显示解释性空态。

## 验证

Rust/path fixtures 或纯领域 tests、React project view tests。

## 风险

路径归一化不能访问文件系统或丢失展示路径。
