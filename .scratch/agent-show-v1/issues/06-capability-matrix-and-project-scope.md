# 06 — 能力矩阵与项目视图

Status: completed

## Outcome

严格区分 Visibility 与 Compatibility，并在项目视图中呈现继承的用户作用域资产。

## Scope

- 四种矩阵关系：当前可见、理论兼容、明确不兼容、未知。
- 项目资产与继承用户资产。
- 从矩阵单元格追溯 Agent、occurrence 和 scope。
- Agent 详情中的 compatible-but-not-visible。

## Acceptance

- 四种关系状态均有 fixture 覆盖。
- 当前可见不会被理论兼容替代。
- 项目视图正确合并但不混淆两个作用域。

## Dependencies

- 03
- 04
- 05

## Comments

- 2026-07-29：已完成四态矩阵、项目 direct/inherited 视图和 Agent compatible-but-not-visible。
- 全量门禁：Rust 32 passed / 1 ignored；React 13 passed；fmt、Clippy、typecheck、Rust/前端 build 通过。
- 浏览器运行环境没有可用会话；已在 Harness delivery evidence 记录 Testing Library、生产构建和静态安全审计替代证据。
