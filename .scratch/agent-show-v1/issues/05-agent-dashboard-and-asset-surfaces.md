# 05 — Agent 首页与资产浏览界面

Status: ready-for-agent

## Outcome

完成 prototype A 对应的生产首页、Agent 详情、Skill 列表、MCP 列表和注意事项导航。

## Scope

- Agent 卡片摘要、证据表和 attention panel。
- 独立 Skill/MCP 列表与详情。
- 加载、缓存、刷新、错误、空状态。
- 虚拟化大列表与可访问键盘操作。
- zh-CN/en-US 本地资源和语言切换。

## Acceptance

- UI 测试通过可访问角色与可见文本定位。
- 缓存内容约 0.5 秒可见。
- 不加载远程字体、图标或 CDN 资源。
- 前端无文件系统、配置或 SQLite 直接访问。

## Dependencies

- 01
- 03
- 04
