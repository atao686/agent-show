# Coding Report

变更 `SnapshotRepository`、Tauri command、SnapshotClient、设置页、i18n 和测试。清理在单事务中删除本应用 snapshot/cache rows，保留 schema 并写入四个内置 Agent 的 `not-found` 空快照；随后可正常重扫。

`clear_snapshot_cache` 使用现有 `DeepScanController` 取得独占任务位，活动扫描时拒绝，且清理结束后释放。快速发现也取得同一任务位，避免启动自动刷新与清理交错写入。UI 采用二次确认，成功只 reload、不自动扫描。

实现保持数据库文件和所有目标 Agent/Skill/MCP 文件不变；未扩大到系统缓存或删除数据库。

首轮 `cargo fmt --check` 仅发现排版差异；执行 `cargo fmt` 后复验全部通过。
