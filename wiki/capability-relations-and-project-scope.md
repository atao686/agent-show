# 能力关系与项目作用域

## 四态关系

矩阵对每个 Agent × asset 只返回一种关系：

1. `visible`：当前快照中的 occurrence 明确包含该 Agent。事实优先级最高。
2. `compatible`：当前不可见，但 Agent Definition 显式声明支持对应 Skill 格式或 MCP transport。
3. `incompatible`：当前不可见，且 Definition 显式声明不支持。
4. `unknown`：没有足够的显式声明；不得从配置路径或安装位置推断。

理论关系不是运行时验证。矩阵和 Agent 详情必须显示 Definition source 与“未运行验证”提示。

## 项目有效资产

项目身份键在前端做纯字符串归一：去首尾空白、统一为反斜杠、移除末尾分隔符、Windows 大小写不敏感。展示仍使用首次发现的原始路径。

- direct：`scope=project` 且归一化 `projectRoot` 匹配的 occurrence。
- inherited：`scope=user`，并对项目 direct occurrences 涉及的 Agent 可见。

同一 logical asset 可同时出现 direct 和 inherited occurrence；不得静默覆盖或改变原 scope。

## 权威实现与测试

- Definition 与关系引擎：`src-tauri/definitions/agents.json`、`src-tauri/src/lib.rs`
- 关系测试：`src-tauri/tests/capability_matrix.rs`
- 页面：`src/screens/CapabilityMatrix.tsx`、`src/screens/ProjectBrowser.tsx`
- 集成验收：`src/App.test.tsx`

## 外部声明来源

- Claude Code：`https://code.claude.com/docs/en/slash-commands`、`https://code.claude.com/docs/en/mcp`
- Codex：`https://developers.openai.com/plugins/concepts/skills`、`https://learn.chatgpt.com/docs/extend/mcp`
- Kimi：`https://www.kimi.com/code/docs/en/kimi-code-cli/customization/skills.html`、`https://www.kimi.com/code/docs/en/kimi-code-cli/customization/mcp.html`
- OpenCode：`https://opencode.ai/docs/skills`、`https://opencode.ai/v2/docs/mcp-servers`

## 安全边界

这些视图只消费脱敏快照，不扫描新目录、不运行 Agent、不连接 MCP、不修改任何目标配置。
