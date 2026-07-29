# 桌面 UI 与本地状态

## 页面边界

生产 UI 位于 `src/`，包含 Overview/Attention、Agent detail、Skill browser 和 MCP
browser。Capability Matrix、Compatibility、Projects 与深度扫描属于后续工单。

## 数据流

`src/inventory/useInventory.ts` 首先读取 Rust/SQLite 的最近完整快照，然后在后台执行
quick discovery 并重新读取 Agent、Skill、MCP 三类安全 DTO。刷新失败会保留旧快照；
generation guard 防止较旧异步结果覆盖较新刷新。

前端不直接扫描磁盘，不把资产复制到 localStorage。localStorage 只保存
`agent-show.locale`；首次语言按系统语言选择。

## 大列表与可访问性

Skill/MCP 使用 `src/components/VirtualList.tsx` 的固定行 windowing。列表支持
ArrowUp、ArrowDown、Home、End 和 Enter，并以 listbox/option 语义公开选择状态。

## 安全展示

Agent detail 只展示 occurrence 明确声明的 `agentIds` 可见关系，不推断兼容性。
MCP 页面只展示 Rust DTO 已脱敏字段，并持续声明静态有效性不等于已连接或健康。

## 验证

主要前端验收位于 `src/App.test.tsx`；构建和全项目命令见
`.harness/rules/quality-gates.md`。
