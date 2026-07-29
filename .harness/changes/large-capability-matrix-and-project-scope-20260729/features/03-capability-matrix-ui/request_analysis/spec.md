# Spec

## 目标

提供可搜索、可键盘使用、不会混淆 Visibility 与 Compatibility 的能力矩阵。

## 范围

- Skill/MCP 行、Agent 列、四态图例与筛选。
- 虚拟化行、键盘移动/选择和单元格详情。
- loading/error/empty 与本地双语。

## Out of Scope

- 项目有效集合和修改操作。

## Acceptance

1. 四种状态都有独立文本和视觉语义。
2. 单元格详情能追溯 occurrence/scope 或 Definition 声明。
3. 大 fixture DOM 有界；键盘可移动并打开详情。
4. 当前可见不会被 compatible 文案替代。
5. loading/error/empty 和中文/英文完整。

## 验证

Testing Library、虚拟列表大 fixture、键盘与 locale tests。

## 风险

二维键盘模型、窄屏和大矩阵性能。
