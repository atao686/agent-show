# 参考实现策略

Agent Show 是独立实现，不是 Skills Manager 或其他现有工具的 fork。

## 可以借鉴

- Agent 的标准 Skill/MCP/配置路径等公开事实
- Windows 长路径、符号链接、路径规范化、权限拒绝等边界情况
- 已公开记录的性能故障和测试场景
- Tauri、SQLite、Windows 打包与发布流水线的通用工程模式

## 默认自行实现

- 领域模型与 SQLite schema
- Agent Presence State 和 Discovery Evidence 推导
- Logical Asset、Asset Occurrence、Visibility 与 Compatibility
- MCP Sanitized Summary 和秘密清除边界
- Tauri command DTO、前端状态、UI 与测试

## 代码复用规则

默认不逐行复制上游实现。确有必要复用独立、成熟的代码时：

1. 先确认许可证与目标项目 Apache-2.0 的兼容性。
2. 记录上游仓库、提交、原文件和本地改编文件。
3. 保留原版权和许可证声明，并更新第三方 NOTICE。
4. 使用 Agent Show 自己的公开行为测试重新验证只读和隐私边界。

截至 2026-07-29，当前生产代码没有复制 Skills Manager 源码；其作用仅限于
产品对比和边界案例参考。
