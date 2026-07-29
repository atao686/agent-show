# 功能任务：扫描快照接入

| ID | 任务 | 对应验收 | 验证信号 | 状态 |
| --- | --- | --- | --- | --- |
| T1 | 把 fixture 入口重构为共用 evidence pipeline | AC1、AC6 | 主边界测试通过 | delivered |
| T2 | 演进 SQLite schema 与 DTO，保存版本和耗时 | AC2、AC3 | round-trip 测试通过 | delivered |
| T3 | 接入 production Windows source、Tauri AppState 和前端启动刷新 | AC4、AC6 | Rust build 与 UI client 测试通过 | delivered |
| T4 | 验证重复扫描稳定性和事务保护 | AC5、AC6 | 集成测试通过 | delivered |
