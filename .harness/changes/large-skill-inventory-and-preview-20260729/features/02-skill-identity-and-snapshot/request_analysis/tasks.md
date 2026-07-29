# 功能任务：Skill 身份与快照

| ID | 任务 | 对应验收 | 验证信号 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 先添加身份、冲突、关系和正文缺失的 repository tests | AC1-AC7 | focused tests 先失败 | delivered |
| T2 | 扩展 SQLite schema 与事务快照写入 | AC1-AC6 | migration/rollback tests 通过 | delivered |
| T3 | 实现 Logical Asset 归并、冲突和 skillCount | AC1-AC6 | identity tests 通过 | delivered |
| T4 | 暴露脱敏 Skill inventory DTO/query | AC7 | serialization/query tests 通过 | delivered |
| T5 | 自审迁移兼容、事务和敏感内容边界 | AC2、AC5 | review 无 MUST FIX | delivered |
