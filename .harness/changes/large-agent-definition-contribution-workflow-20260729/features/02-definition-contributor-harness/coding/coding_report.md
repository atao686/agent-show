# Coding Report

## 目标

提供一条稳定、只读、离线且不会回显 Definition 正文的贡献验证入口。

## 变更文件

- `src-tauri/src/bin/validate-definitions.rs`
- `src-tauri/tests/definition_contributor.rs`
- `src-tauri/tests/fixtures/definitions/*.json`
- `package.json`

## 实现与范围纪律

CLI 仅使用标准库读取最多一个显式文件，并复用 Feature 01 的 Rust 权威校验。无参数时
验证编译进应用的 Catalog。成功仅输出 schema version 和 Agent 数量；读取、用法与
验证错误均不输出输入正文。未实现生成、修复、联网或 Agent 执行。

## 替代方案

未增加 Node 校验库或独立 schema runtime，避免两套语义和新依赖。npm script 只作为
跨仓库入口，实际校验仍由 Rust 完成。

## 风险

Cargo CLI 首次运行需要本机 Rust 工具链；这是贡献者开发工作流，不影响最终用户运行。

## 验证

CLI 3 tests、Definition 5 tests、`npm run definitions:check`、fmt、Clippy passed。
