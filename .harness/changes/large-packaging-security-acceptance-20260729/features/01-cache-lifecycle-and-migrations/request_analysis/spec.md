# Spec

## 目标与价值

用户可移除 Agent Show 本地索引而不触碰任何 Agent、Skill 或 MCP 文件；历史 SQLite schema 仍可安全升级。

## 范围

- Rust repository 原子清理本应用 snapshot/cache tables。
- Tauri `clear_cache` 命令和前端设置入口、明确确认与成功/失败状态。
- 清理后返回空缓存快照；下次快速发现可重建。
- migration、清理和目标文件不变测试。

## Out of Scope

- 删除数据库文件、清理 Agent 配置、自动重扫、操作系统缓存。

## 假设与状态

- 清理只影响当前应用数据目录中的 SQLite。
- 运行中的深度扫描时拒绝清理，避免竞态。
- 成功、失败、进行中与确认状态均可观察。

## 验收标准

1. 清理事务删除 snapshot/cache 内容但保留 schema，可再次扫描。
2. Agent/Skill/MCP 目标文件内容和元数据不变。
3. 活动深度扫描期间清理被拒绝。
4. UI 需要显式确认；成功后显示空快照且不自动扫描。
5. 受支持历史 schema migration tests 通过。

## 验证

Rust integration、React interaction、全量 typecheck/build。

## 风险

错误扩大删除范围；扫描与清理竞态；前端误触。
