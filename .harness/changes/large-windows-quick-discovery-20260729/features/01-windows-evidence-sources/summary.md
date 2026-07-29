# 功能摘要：Windows 证据源

## 状态

delivered

## 目标

提供可测试、只读、不会执行 Agent 的 Windows 快速发现证据适配器。

## 范围

PATH 多实例、当前命中、声明式配置路径、可信安装元数据、重复与错误隔离。

## 不在范围

SQLite、Tauri command、Skill/MCP、深度发现。

## 当前阶段

已完成编码、测试、Clippy、格式与只读边界审查。

## 验证证据

- Windows adapter tests：2 passed。
- Rust full tests：4 passed。
- Clippy/format/diff check：passed。

## 风险

便携安装可能缺少可信版本元数据，按决策保留未知。

## 下一步

进入 `02-snapshot-integration`。
