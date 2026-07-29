# 项目概览

能力矩阵的四态优先级和项目 direct/inherited 规则见
`wiki/capability-relations-and-project-scope.md`。

## 产品目标

Agent Show 是只读、离线的 Windows 本机 Agent 资产浏览器，用于展示
Claude Code、Codex、Kimi CLI、OpenCode 及其 Skill/MCP 关系。

## 目标用户

在同一台 Windows 电脑上使用多个 AI 编程 Agent、但难以确认安装位置和
能力可见关系的开发者。

## 当前可用切片

Tauri 2 + React 桌面壳、声明式 Agent Definition Catalog、真实 Windows
快速发现、Skill 资产身份/冲突/静态有效性、SQLite 扫描快照和受限
`SKILL.md` 预览、Windows 原生多目录选择或手工路径驱动的可控深度发现、自身缓存清理以及
Windows NSIS 离线安装包已经贯通。
Agent Definition 已具有 version 1 JSON Schema、Rust 权威语义校验、贡献者 CLI 和安全
fixture 合同；新增 Agent 由维护者或社区贡献并随应用发布，产品用户不注册 Definition。

## 技术栈

- Tauri 2、Rust 2024、rusqlite
- React 19、TypeScript、Vite、Vitest
- Windows WebView2

## 关键模块

- `src-tauri/src/lib.rs`：领域结论、SQLite 和前端 DTO
- `src-tauri/src/desktop.rs`：Tauri 命令与应用生命周期
- `src-tauri/src/windows.rs`：只读 Windows 快速发现适配器
- `src-tauri/src/deep.rs`：有界、可取消、不跟随链接的深度遍历
- `src-tauri/src/skills.rs`：受限 Skill 发现、指纹、增量缓存和预览边界
- `src-tauri/definitions/agents.json`：内置 Agent 定义
- `src-tauri/definitions/agent-definition.schema.json`：Definition version 1 结构合同
- `src/`：Agent 指挥台前端

## 数据与集成

Rust 后端只读本机证据并保存脱敏 SQLite 扫描快照。前端不直接读取
文件系统、注册表、包管理器或数据库。首版不联网。

## 构建与验证

主要命令见 `.harness/rules/quality-gates.md`。验收机 production smoke 位于
`src-tauri/tests/acceptance_machine.rs`，默认忽略，需显式 `--ignored` 执行。

## 知识来源

详见 `wiki/sources-index.md`。

Skill 资产的数据和安全边界见 `wiki/skill-inventory-and-preview.md`。

MCP 资产、配置方言与强制脱敏边界见 `wiki/mcp-inventory-and-redaction.md`。

生产桌面页面、缓存优先状态、虚拟列表和前端安全边界见
`wiki/desktop-ui-and-local-state.md`。

显式根目录、遍历边界、取消和原子快照语义见
`wiki/controlled-deep-discovery.md`。

缓存清理、离线发行边界、NSIS 和当前机器验收口径见
`wiki/windows-packaging-and-acceptance.md`。

新增 Agent 的字段、安全路径、fixture 与评审流程见
`docs/agent-definitions.md`。

## 领域说明

术语以 `CONTEXT.md` 为准，架构约束以 `docs/adr/` 为准。

## 待确认问题

- 公开发布前仍需 Windows 代码签名和 SmartScreen/Release 流程决策。
