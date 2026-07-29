# 功能 Spec：Skill 身份与快照

## 用户目标

看到真实 Skill 数量和同名冲突，不因多个 Agent 引用或相同名称而误合并。

## 用户价值

资产身份、出现位置和 Agent 可见关系可以分别查询和追溯，刷新后仍能快速展示。

## 范围

- 新增 Logical Asset、Asset Occurrence、Visibility、Static Validity finding 和 Name Conflict 表。
- 仅按可靠 SHA-256 合并 occurrence；名称只用于展示和冲突分组。
- 同名异指纹或缺少可靠身份的 occurrence 保持独立逻辑资产并记录冲突。
- 快照事务替换本轮 Skill 资产关系并更新 Agent `skillCount`。
- 提供不含正文的 Skill inventory DTO/query。

## 不在范围

- MCP schema、项目 UI、预览正文、完整 Skill 页面。
- 保存扫描历史或原始 `SKILL.md`。

## 假设

- 单次扫描快照是当前事实；旧 Skill 关系随成功事务替换。
- 相同指纹代表首版可接受的可靠内容身份。

## 依赖

- `01-skill-occurrence-discovery`。
- 现有 SQLite snapshot repository。

## 可观察验收标准

- AC1：同指纹、不同路径 occurrence 归属于一个 Logical Asset，且各自来源/作用域可查。
- AC2：同名异指纹产生独立 Logical Asset 和 Name Conflict，不能静默合并。
- AC3：缺少可靠指纹的同名 occurrence 保持独立并产生冲突。
- AC4：每个 Visibility 可追溯 Agent、occurrence 和 scope。
- AC5：SQLite schema 和数据库值不包含完整 `SKILL.md` 正文。
- AC6：Agent `skillCount` 按可见逻辑资产确定性计算，重复 occurrence 不重复计数。
- AC7：Skill inventory DTO 使用 camelCase，包含资产、occurrence、validity 和 conflict 摘要且不含正文。

## 失败与边缘状态

- Skill 写入失败使整个快照事务回滚，旧快照仍可查询。
- 空扫描清空本轮 Skill 关系并把计数更新为零，不影响 Agent evidence。

## 验证方式

Rust repository/integration tests，并直接查询 SQLite 验证正文缺失。

## 风险

- migration 必须兼容已存在的工单 02 数据库。
- 多 Agent 共用路径会产生多条 Visibility，但不能重复存 occurrence。
