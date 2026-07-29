# 编码报告

## 状态

delivered

## 变更文件

- `src-tauri/src/windows.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/definitions/agents.json`
- `src-tauri/tests/windows_discovery.rs`

## 实施说明

- 新增只读 `WindowsEnvironment` 与 `discover_windows_evidence` 适配器。
- 每个 PATH 目录对同一 Agent 只保留一个命令实例，目录按 Windows
  大小写语义去重，首个实例标记为当前 PATH 命中。
- Agent Definition 增加声明式 `packageNames`，只读取不超过 64 KiB 的
  `package.json` 中 `name`/`version`；配置位置只读取文件元数据。
- fixture-only 类型提升为 production/fixture 共用 `DiscoveryEvidence`，
  并保留兼容 alias。

## 范围纪律

没有接入 SQLite/Tauri，没有读取 Agent 配置正文，也没有实现 Skill、MCP
或递归扫描。没有新增依赖。

## 拒绝的更宽方案

- 未使用 `Agent --version`：会启动 Agent。
- 未枚举整个 npm/Python 安装树：超出快速发现高置信度边界。

## 偏离计划

无。

## 风险

`packageNames` 只覆盖已知 npm 包名；Kimi 的原生/便携 exe 版本仍可能未知。

## 验证

- focused Windows adapter tests：2 passed。
- Rust full test：4 passed。
- Clippy `-D warnings`：passed。
- `cargo fmt --check` 初次发现排版差异，执行 formatter 后通过。
