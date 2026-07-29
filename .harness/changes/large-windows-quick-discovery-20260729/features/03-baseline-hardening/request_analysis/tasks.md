# 功能任务：本机基线与加固

| ID | 任务 | 对应验收 | 验证信号 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 运行 production 本机快速发现并记录 DTO | AC1、AC2 | smoke 测试输出与耗时 | delivered |
| T2 | 验证目标路径扫描前后未变化 | AC3 | 元数据/内容断言通过 | delivered |
| T3 | 执行 Rust 和 npm 全量质量门禁 | AC4 | 所有命令 exit 0 | delivered |
| T4 | 独立视角审查范围、安全与回归风险 | AC5 | review 无 MUST FIX | delivered |
| T5 | 更新 README、工单状态与 Harness 交付证据 | AC1-AC5 | 文档与结果一致 | delivered |
