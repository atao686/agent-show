# 知识来源索引

## 工单10新增来源

- `src-tauri/src/desktop.rs`：Rust-only Windows 原生多目录选择 command。
- `src/screens/DeepDiscovery.tsx`、`src/App.test.tsx`：选择、取消、去重、忙碌态与错误脱敏。
- `https://v2.tauri.app/plugin/dialog/`：Tauri Dialog 插件 Rust 初始化和目录选择 API。
- `https://v2.tauri.app/security/permissions/`：Tauri capability/permission 安全模型。

## 工单09新增来源

- `docs/agent-definitions.md`：新增 Agent 的声明式字段、证据、fixture 和评审流程。
- `src-tauri/definitions/agent-definition.schema.json`：Definition version 1 机器可读结构合同。
- `src-tauri/src/bin/validate-definitions.rs`：贡献者只读验证入口。
- `src-tauri/tests/definition_catalog.rs`、`src-tauri/tests/definition_contributor.rs`：
  结构、语义、CLI、脱敏和只读合同测试。

## 工单08新增来源

- `wiki/windows-packaging-and-acceptance.md`：缓存清理、离线发行、NSIS 与验收口径。
- `scripts/release-audit.mjs`：远程资源、权限、updater/tray 和依赖许可证自动审计。
- `scripts/windows-package-probe.ps1`：packaged 进程树资源、TCP 和关闭退出验收。
- `https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model`：WebView2 多进程模型权威来源。

## 工单07新增来源

- `wiki/controlled-deep-discovery.md`：显式根、遍历边界、取消和原子快照语义。
- `src-tauri/src/deep.rs`：有界只读遍历权威实现。
- `src-tauri/tests/deep_discovery.rs`、`src-tauri/tests/deep_snapshot.rs`：并发、排除、取消、哈希和快照原子性权威测试。
- `src/screens/DeepDiscovery.tsx`：深度发现页面与任务状态实现。

## 工单06新增来源

- `wiki/capability-relations-and-project-scope.md`：四态优先级、项目 direct/inherited 和官方声明来源索引。
- `src-tauri/tests/capability_matrix.rs`：关系引擎权威测试。
- `src/screens/CapabilityMatrix.tsx`、`src/screens/ProjectBrowser.tsx`：矩阵与项目页面实现。

## 使用方式

这里记录可复用的事实来源；`wiki/` 只沉淀结论，决策关键处回到原始文件核对。

## 代码来源

| 名称 | 路径 | 何时查阅 | 状态 |
| --- | --- | --- | --- |
| Rust discovery-to-snapshot 边界 | `src-tauri/src/`、`src-tauri/tests/` | 后端发现、持久化、DTO 变更 | authoritative |
| Windows 验收机 smoke | `src-tauri/tests/acceptance_machine.rs` | 本机基线、3 秒预算、只读元数据对比 | acceptance-only |
| Skill 资产与预览边界 | `src-tauri/src/skills.rs`、`src-tauri/tests/skill_*.rs` | Skill 发现、身份、冲突、快照与预览变更 | authoritative |
| MCP 资产与脱敏边界 | `src-tauri/src/mcp.rs`、`src-tauri/tests/mcp_*.rs` | MCP 配置解析、发现、脱敏、身份与快照变更 | authoritative |
| Agent Definition Catalog | `src-tauri/definitions/agents.json`、`src-tauri/definitions/agent-definition.schema.json`、`src-tauri/src/bin/validate-definitions.rs` | Agent 识别知识、结构合同与贡献验证 | authoritative |
| React UI | `src/` | 前端展示与命令调用 | authoritative |
| 可控深度发现 | `src-tauri/src/deep.rs`、`src-tauri/tests/deep_*.rs` | 深度遍历、取消、并发和原子快照变更 | authoritative |
| Windows 发行验收 | `scripts/release-audit.mjs`、`scripts/windows-package-probe.ps1`、`src-tauri/tauri.conf.json` | 权限、CSP、许可证、NSIS 和资源/进程验收 | authoritative |
| 桌面 UI 自动化验收 | `src/App.test.tsx`、`src/test/setup.ts` | 缓存/刷新、导航、双语、虚拟列表、预览和脱敏回归 | authoritative |

## 文档来源

| 名称 | 路径 | 何时查阅 | 状态 |
| --- | --- | --- | --- |
| 产品 Spec 与工单 | `.scratch/agent-show-v1/` | 范围、验收、任务顺序 | user-maintained |
| 领域词汇 | `CONTEXT.md` | 命名与领域边界 | authoritative |
| ADR | `docs/adr/` | 架构与安全决策 | authoritative |
| 产品规格 | `docs/product-spec.md` | 产品行为与非目标 | authoritative |
| Claude Code MCP 文档 | `https://code.claude.com/docs/en/mcp` | Claude MCP 配置结构和 scope | external |
| Codex MCP 文档 | `https://learn.chatgpt.com/docs/extend/mcp?surface=cli` | Codex `mcp_servers` TOML 字段 | external |
| OpenCode MCP 文档 | `https://opencode.ai/v2/docs/mcp-servers` | OpenCode local/remote MCP 配置结构 | external |

## 运行与验证来源

| 名称 | 路径 | 何时查阅 | 状态 |
| --- | --- | --- | --- |
| npm/Rust 配置 | `package.json`、`src-tauri/Cargo.toml` | 构建、测试、依赖 | authoritative |
| GitHub 仓库 | `https://github.com/atao686/agent-show` | 远端分支与交付 | external |

## 待确认来源

- Windows 包管理器记录在实现真实安装发现时按实际证据补充。
