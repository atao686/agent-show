# 功能任务：Skill occurrence 发现

| ID | 任务 | 对应验收 | 验证信号 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 定义 scope、validity、occurrence 与显式 project root 契约 | AC1-AC4 | Rust 类型测试与序列化测试 | delivered |
| T2 | 先添加用户/项目位置、四态和错误隔离 fixture 测试 | AC1-AC6 | focused tests 先失败 | delivered |
| T3 | 实现受限目录枚举、正文读取、元数据提取和 SHA-256 | AC1-AC6 | `skill_discovery` tests 通过 | delivered |
| T4 | 自审只读、非递归、CWD 与异常隔离边界 | AC2、AC5、AC6 | review 无 MUST FIX | delivered |
