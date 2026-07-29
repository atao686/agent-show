# 功能任务：Windows 证据源

| ID | 任务 | 对应验收 | 验证信号 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 将 fixture-only 证据类型整理为 production/fixture 共用契约 | AC6 | 现有主边界测试继续通过 | delivered |
| T2 | 添加受控环境与临时目录驱动的 Windows adapter 测试 | AC1-AC5 | `windows_discovery` 测试先失败后通过 | delivered |
| T3 | 实现 PATH、配置位置和安全包元数据发现 | AC1-AC6 | focused Rust tests 通过 | delivered |
| T4 | 自审只读边界、重复处理和错误隔离 | AC2、AC4、AC5 | code review 无 MUST FIX | delivered |
