# MCP 浏览器 Spec

## 目标与价值

以脱敏摘要浏览 MCP logical assets，同时明确静态配置不代表连接或健康。

## 范围

- 搜索、transport/scope/validity 筛选、固定行虚拟列表和键盘选择。
- 详情：safe command/endpoint、环境/Header 名、参数计数、fingerprint、冲突。
- 全部 occurrences/visibility 和 config findings。
- 页面 loading/error/empty/no-results。
- secret canary UI regression。

## 不在范围

- 原始 config/arguments/value、连接/启动/探测/认证、Compatibility。

## 验收标准

- AC1：搜索/筛选和虚拟键盘列表准确。
- AC2：详情只包含 DTO 安全字段，所有值型 canary/原始参数不可见。
- AC3：occurrence 和 finding 保留 source/scope/agent/validity。
- AC4：页面明确“静态配置、未连接/未探测”，不使用 healthy/online/runnable。
- AC5：conflict/loading/error/empty/no-results 均可观察，中英文完整。

## 验证

大 fixture、keyboard、canary、文案和浏览器检查。

## 风险

安全字段可能因文案重新组合被误解；字段按名称/值分区且只展示 DTO 内容。
