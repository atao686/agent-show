# MCP 身份、快照与安全 DTO Spec

## 目标

把 MCP occurrence 可靠归并为 Logical Asset，并只持久化/返回脱敏资产、关系、validity 和冲突。

## 用户价值

用户能通过后端清单可靠地区分同名不同 MCP，同时看到 Agent/作用域关系和安全状态。

## 范围

- Sanitized Summary 指纹身份、同名异指纹冲突和 occurrence/visibility。
- SQLite schema、事务快照、`mcpCount`/`warningCount` 统计。
- `McpInventoryDto` 和只读 Tauri query。
- SQLite、DTO、缓存、错误/日志 sink 的 canary 防泄漏测试。

## 不在范围

- 完整前端 MCP 页面、编辑/启停、历史版本或原始配置。

## 假设

- 相同脱敏规范化指纹可以跨可见 Agent 合并；名称永远不是唯一身份。
- 无可靠指纹的 invalid/unknown occurrence 使用安全来源标识保持分离。

## 依赖

- Features 01-02；现有 Skill 资产与 SQLite 快照模式。

## 数据与状态

- Asset：ID、名称、transport、安全 endpoint/command 摘要、fingerprint、conflict。
- Occurrence：安全 source path、scope、project root、validity/detail、agent IDs 和安全计数/名称列表。

## 验收标准

- AC1：相同安全指纹合并为一个资产；同名异指纹保持独立并标记冲突。
- AC2：occurrence、visibility、scope、validity 在 SQLite round-trip 后不丢失。
- AC3：Agent `mcpCount` 和 warning 统计与 inventory 一致。
- AC4：DTO camelCase/kebab-case 契约稳定且不包含原始配置、参数值、环境变量值、Header 值。
- AC5：secret canary 不存在于 DTO JSON、SQLite 文件、缓存、错误和受控日志 sink。
- AC6：Tauri query 只读取持久化安全快照，不读取原始配置。

## 验证

- Repository round-trip、identity/conflict、DTO contract、直接 DB byte-scan tests。
- Cargo test/Clippy/format/build。

## 风险

- 身份材料过少造成误归并；测试覆盖同名不同 endpoint/command。
