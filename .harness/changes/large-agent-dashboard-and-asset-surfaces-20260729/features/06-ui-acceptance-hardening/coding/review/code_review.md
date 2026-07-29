# Code Review

## 结论

通过，无 `MUST FIX`。

## 已修复

- `MUST FIX`：首次语言一度被改为固定中文，与“跟随系统语言”不符。已恢复
  `navigator.language` 检测，并在测试环境显式模拟中文系统。
- `LOW`：Testing Library 的宽泛按钮查询会同时命中 Agent 卡与 Attention。测试改为
  在语义容器内查询，避免假阳性。

## INFO

- refresh 使用 generation/alive guard，失败时保留最近完整快照。
- Agent 详情只按 occurrence `agentIds` 展示当前可见事实，不推断 Compatibility。
- MCP secret canary 不进入 DOM；静态有效性没有包装成运行健康状态。
