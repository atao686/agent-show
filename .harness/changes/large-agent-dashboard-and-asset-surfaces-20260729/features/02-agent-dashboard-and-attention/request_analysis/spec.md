# Agent 首页与 Attention Spec

## 目标与价值

完成 Prototype A 生产首页，使用户一眼看清四个 Agent、资产统计和优先异常。

## 范围

- summary strip、四个 Agent 卡片、扫描 freshness。
- Attention：config-only、warning、Skill/MCP conflict、invalid 和 MCP finding。
- Attention 点击导航到 Agent/Skill/MCP 目标。
- 首页 loading/error/empty 状态与本地化。

## 不在范围

- Agent 完整详情、Compatibility、项目统计的推断。

## 验收标准

- AC1：四个 Agent 始终按 Snapshot 显示 presence、安装摘要和 Skill/MCP/warning count。
- AC2：Attention 对 config-only、conflict、invalid/finding 生成不重复、可定位项目。
- AC3：点击卡片或 Attention 使用可访问控件进入正确 surface/selection。
- AC4：无 attention 时显示明确安全空状态；局部资产错误不会移除 Agent 卡片。
- AC5：中英文标题、presence 和 action 文案完整。

## 验证

Accessible role/text fixtures 与浏览器视觉检查。

## 风险

Snapshot warning 与 inventory finding 重复；按稳定 issue key 去重。
