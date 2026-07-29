# Agent 首页与资产浏览界面主计划

## 需求与分类

- 来源：`.scratch/agent-show-v1/issues/05-agent-dashboard-and-asset-surfaces.md`
- 分类：large
- 项目类型：frontend
- 策略：按共享生产壳和独立可见流程拆分
- 置信度：high

## 目标

以 Prototype A 的信息层级重写生产 UI，提供缓存优先的 Agent 首页、Attention、
Agent 详情、Skill/MCP 独立浏览器、虚拟列表、键盘操作和本地双语资源。

## 影响边界

- 根仓库 `src/` React 前端与测试。
- 复用现有 Tauri `get_snapshot`、`run_quick_discovery`、
  `get_skill_inventory`、`preview_skill`、`get_mcp_inventory`。
- 预计不修改 Rust 数据模型，不新增 npm/Rust 依赖。

## 范围

- 生产导航、缓存首屏、后台刷新、错误保留、离线说明和语言切换。
- Agent 汇总卡片、Attention、安装/证据/当前可见资产详情。
- Skill/MCP 搜索、筛选、固定行虚拟化、键盘选择、详情与全部页面状态。
- MCP 只展示 Rust DTO 中的脱敏摘要，并明确 Static Validity 不是运行健康。
- 本地 `zh-CN` / `en-US` 资源，默认跟随系统并可本地记忆。

## 不在范围

- Capability Matrix、Compatibility、compatible-but-not-visible、项目视图。
- 深度发现、缓存清理、安装包、发布。
- Skill/MCP 修改、启停、安装、删除、连接或探测。
- 远程资源、遥测、更新检查和网络能力。

## 功能队列

| 顺序 | 功能 | 可用切片信号 | 状态 |
| --- | --- | --- | --- |
| 01 | production-shell-and-local-state | 双语生产壳先显示缓存并安全刷新 | completed |
| 02 | agent-dashboard-and-attention | 首页能回答 Agent 状态和优先注意项 | completed |
| 03 | agent-detail | Agent 卡片可追溯安装、证据和当前可见资产 | completed |
| 04 | skill-browser | 大量 Skill 可键盘浏览并安全预览 | completed |
| 05 | mcp-browser | MCP 可按脱敏摘要和 occurrence 浏览 | completed |
| 06 | ui-acceptance-hardening | 完整流程、离线资源、性能和全项目门禁通过 | completed |

## 验证

- Vitest / Testing Library 只用 accessible role 与可见文本定位。
- 大 fixture 断言虚拟列表 DOM 数量受限且键盘选择正确。
- 缓存首屏计时、刷新失败保留、双语完整性和 MCP canary tests。
- 本地浏览器交互/视觉/网络资源检查。
- TypeScript、Vitest、Vite、Cargo、Clippy、Tauri build。

## 用户授权

2026-07-29：用户明确回复“确认落盘并继续实施工单05”，授权计划落盘和连续实施。
已确认不新增依赖。
