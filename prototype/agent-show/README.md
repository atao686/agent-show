# Agent Show UI Prototype

> THROWAWAY PROTOTYPE — this is not production application code.

Question: **Agent Show 首页与核心浏览流程应该长什么样？**

Run from the repository root:

```powershell
npm.cmd run prototype
```

Open `http://127.0.0.1:4173/prototype/agent-show/?variant=A`.

Variants:

- `A` — Agent 指挥台：Agent-first 卡片、问题摘要、证据表
- `B` — 能力矩阵：Agent × Skill/MCP 关系与资产检查器
- `C` — 证据浏览器：树形导航、证据链、路径检查器

Use the floating bottom bar or the left/right arrow keys to switch. Variant selection is stored only in the URL; all other state is in memory.
