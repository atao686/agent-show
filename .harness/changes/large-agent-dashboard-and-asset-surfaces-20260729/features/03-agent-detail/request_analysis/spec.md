# Agent 详情 Spec

## 目标与价值

让用户从 Agent 卡片追溯运行时安装、证据和当前可见 Skill/MCP occurrence。

## 范围

- Agent 头部/presence、全部安装实例及 PATH-selected 标识。
- discovery evidence。
- 通过 occurrence `agentIds` 连接当前可见 Skill/MCP，并显示 scope/validity。
- 无安装、无证据、无资产和局部错误状态。

## 不在范围

- Compatibility、compatible-but-not-visible、项目继承。

## 验收标准

- AC1：选择任意 Agent 后详情标题、presence 与计数对应。
- AC2：所有安装和证据均可追溯，PATH-selected 不被误标。
- AC3：只显示 `agentIds` 含当前 Agent 的 occurrence，并保留 scope/validity。
- AC4：不会把不可见解释为 incompatible。
- AC5：空/错误状态及键盘返回首页可用，中英文完整。

## 验证

多 Agent/多 occurrence fixture、role/text tests、浏览器键盘检查。

## 风险

同一 logical asset 有多 occurrence；详情按 occurrence 呈现而非只按 asset count。
