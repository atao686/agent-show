# 01 — 工程骨架与主扫描链

Status: completed

## Outcome

建立可运行的 Tauri 2 + React + TypeScript 工程，并贯通第一条只读纵向主链：
受控 Windows 发现证据 → Agent Presence State → 脱敏 Scan Snapshot → 前端 Agent 首页。

## Scope

- 建立生产工程骨架，不复用 throwaway prototype 源码。
- 定义 Agent Runtime、Runtime Installation、Discovery Evidence 与 Scan Snapshot 的最小领域类型。
- 内置 Claude Code、Codex、Kimi CLI、OpenCode 四份声明式 Agent Definition。
- 提供 fixture-backed discovery source，覆盖当前机器验收基线。
- 由 Rust 后端拥有扫描编排与 SQLite 快照边界。
- 前端实现 prototype A 的生产版首页基础状态：缓存、刷新、错误、空状态。

## Acceptance

- 首页始终列出四个内置 Agent Runtime。
- fixture 主链得到 Codex/Kimi「命令可用」、Claude Code「仅有配置」、OpenCode「未发现」。
- 不执行任何 Agent 命令。
- 前端只接收目的明确的脱敏 DTO。
- 主链测试从发现输入穿过快照存储，再查询前端 DTO。
- `npm run check`、前端测试和 Rust 测试通过。

## Dependencies

无。

## Comments

- 2026-07-29：由已确认的 v1 Spec 拆分，开始实施。
- 2026-07-29：完成 production React/TypeScript/Vite 骨架、当前机器基线
  SnapshotClient fixture、prototype A 首页首个 TDD 纵向切片。测试、类型检查与
  production build 通过。
- 2026-07-29：`tauri info` 确认 WebView2 可用，但机器缺少 Rust/Cargo 与
  Visual Studio C++ Build Tools/Windows SDK；Rust 主扫描链等待工具链安装后继续。
- 2026-07-29：Rust/Cargo 安装到 D 盘，精简 Visual Studio 2022 Build Tools
  安装到 D 盘并配套 Windows SDK 10.0.26100.0；Tauri 自检全部通过。
- 2026-07-29：完成声明式 Agent Definition Catalog、fixture evidence →
  Presence State → SQLite → frontend DTO 主链、Tauri command 边界和 Windows
  debug EXE。Rust 测试、Clippy、前端测试、类型检查和无 bundle 桌面构建通过。
- 2026-07-29：V1 收尾核对确认实现提交 `9e3a82b` 已进入 `main`，状态修正为
  `completed`。
