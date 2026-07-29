# 决策日志

## 2026-07-29：不引入 UI/i18n/virtualization 依赖

当前只有固定数量页面、两个 locale 和固定高度资产摘要行。使用本地字典、内部
view state 和固定行 windowing 可满足需求，并保持桌面包轻量。

## 2026-07-29：缓存由 Rust/SQLite 拥有

前端首屏调用 `get_snapshot` 读取最近完整快照，不复制资产数据到 localStorage。
localStorage 只保存非敏感语言偏好。

## 2026-07-29：工单 05 只展示当前可见关系

Agent 详情通过 occurrence `agentIds` 连接当前可见 Skill/MCP。理论 Compatibility
和 compatible-but-not-visible 留给工单 06，避免把推断展示成发现事实。

## 2026-07-29：MCP 页面禁止健康措辞

MCP validity 只描述静态配置可解析性；界面明确说明未连接、未探测运行状态。

## 2026-07-29：首次语言跟随系统，偏好只保存 locale

首次打开按 `navigator.language` 选择中文或英文；用户切换后仅在 localStorage 保存
`agent-show.locale`。资产、路径、快照或正文不进入浏览器持久化。
