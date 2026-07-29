# Skill 浏览器 Spec

## 目标与价值

让用户高效浏览大量 Skill logical assets，检查冲突/occurrence 并按需安全预览正文。

## 范围

- 搜索、scope/validity 筛选、固定行虚拟列表和结果计数。
- listbox/option 键盘选择（Arrow/Home/End/Enter）。
- 详情：描述、fingerprint、冲突、全部 occurrences/visibility/validity。
- occurrence 选择和 `SKILL.md` preview loading/error/stale/success。
- 页面 loading/error/empty/no-results。

## 不在范围

- 安装/修改/删除 Skill、Compatibility。

## 验收标准

- AC1：搜索和筛选结果准确且中英文标签完整。
- AC2：500+ fixture 时渲染的 option 数量保持有界，滚动可到达全部项。
- AC3：键盘选择和焦点状态可访问。
- AC4：详情保留冲突、fingerprint、scope、validity 和 agent IDs。
- AC5：preview 只按 occurrence ID 请求，所有 preview 状态可观察。
- AC6：资产加载/错误/空/no-results 不混淆。

## 验证

大 fixture DOM count、键盘事件、preview tests、浏览器滚动。

## 风险

JSDOM 没有真实布局；windowing 接受显式 viewportHeight 并用浏览器补充验证。
