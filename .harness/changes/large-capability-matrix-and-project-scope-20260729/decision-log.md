# 决策日志

## 2026-07-29：Compatibility 由 Agent Definition 显式声明

配置位置只能证明发现规则，不能证明理论兼容性。Skill 格式和 MCP transport 支持状态
必须进入声明式 Catalog；缺少声明得到 `unknown`，显式否定才得到 `incompatible`。

## 2026-07-29：Visibility 优先于 Compatibility

只要扫描快照存在 Agent 与 occurrence 的可见关系，矩阵单元格必须显示 `visible`，
即使定义缺失或声明不支持。这样发现事实不会被理论知识覆盖。

## 2026-07-29：项目有效集合不复制资产

项目页面从 occurrence 的 `projectRoot` 与 `scope` 计算 direct/inherited 展示，
不创建第二份逻辑资产，也不把用户作用域改写成项目作用域。
# Delivery decisions

- 2026-07-29：Visibility 永远优先；Compatibility 只来自显式 Agent Definition，不从路径推断。
- 2026-07-29：项目路径归一仅用于身份键，展示保留原路径；inherited 仅纳入项目 direct occurrences 涉及 Agent 的 user assets。
- 2026-07-29：浏览器 runtime 返回空可用列表，记录为环境限制并采用自动化交互/构建/静态审计替代，不宣称真实窗口已验收。
