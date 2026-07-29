# 生产壳与本地状态 Spec

## 目标与价值

建立所有页面共享的双语生产壳和缓存优先资源状态，让用户快速看到最近快照并在后台安全刷新。

## 范围

- 内部 view state、持久导航、离线说明和未来功能 disabled 项。
- Snapshot/Skill/MCP TypeScript DTO 与 client。
- 首次缓存加载、自动后台 quick refresh、刷新后重新查询、显式刷新按钮。
- 失败时保留最后成功数据并显示非阻断状态。
- `zh-CN` / `en-US` 本地字典、系统默认和 localStorage 语言偏好。

## 不在范围

- 各业务页面完整内容、Router/i18n 依赖、深度扫描。

## 假设与状态

- `getSnapshot` 返回 SQLite 最近完整快照；0.5 秒目标不等待后台刷新。
- 资产查询可独立失败，不能清空成功的 Snapshot。
- localStorage 只存 locale。

## 验收标准

- AC1：缓存 Snapshot resolve 后立即显示壳和 Agent 摘要，不等待 quick refresh。
- AC2：quick refresh 成功后重新查询 Snapshot/Skill/MCP；失败保留旧数据。
- AC3：用户可显式刷新，按钮具有 busy/disabled 和可访问状态。
- AC4：系统 locale 默认、手动切换和持久偏好都可观察，中英文核心文案完整。
- AC5：Skill/MCP 各自加载/错误/成功状态独立。
- AC6：不新增依赖，不访问文件系统/SQLite/网络。

## 验证

Vitest 异步 fixture、计时/调用顺序、locale/localStorage、typecheck/build。

## 风险

异步竞态；用 refresh generation 只提交最新请求结果。
