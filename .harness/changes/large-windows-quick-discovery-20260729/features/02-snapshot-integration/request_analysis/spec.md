# 功能 Spec：扫描快照接入

## 用户目标

点击快速刷新后，首页展示真实本机证据，而不是 fixture 或未实现错误。

## 用户价值

存在状态、安装实例与证据来自同一次真实扫描，并在重启后继续可见。

## 范围

- production 与 fixture 共用 discovery-to-snapshot pipeline。
- 五态优先级：`path-command`、`installation-record`、`config-directory`、`candidate-path`、无证据。
- SQLite 保存扫描耗时、证据元数据、安装版本和 PATH 选中状态。
- 相同文件的安全元数据未变化时复用上次受信结果。
- `run_quick_discovery` 通过 managed database path 执行真实扫描。
- 前端先展示缓存快照，再自动调用快速发现并重新查询；刷新失败不清空可用缓存。
- 首次启动数据库不存在时执行真实快速发现；失败时保留可查询空快照。

## 不在范围

- Skill/MCP 资产表。
- 深度发现进度和取消。
- 前端布局或导航变化。

## 假设

- schema 通过幂等 `ALTER`/迁移兼容工单 01 已有数据库。
- Tauri command 完成后前端继续调用 `get_snapshot`，不改变现有命令名字。

## 依赖

- `01-windows-evidence-sources`。

## 可观察验收标准

- AC1：五种状态均由持久化 Discovery Evidence 确定并可查询追溯。
- AC2：多安装实例、PATH 当前命中和可信版本跨 SQLite 查询保持不变。
- AC3：扫描快照包含非负 `durationMs`，source 为 `quick-discovery`。
- AC4：Tauri `run_quick_discovery` 不再返回“未实现”，使用 AppState 数据库；
  首页完成缓存首屏后自动触发它并加载新快照。
- AC5：同一安全元数据再次扫描时结果稳定，不读取或保存配置正文。
- AC6：扫描失败不破坏最后一次完整快照，SQLite 更新保持事务性。

## 数据与边缘状态

- 所有 Agent 始终存在于 DTO，即便是 `not-found`。
- 空证据仍形成完整四 Agent 快照。
- `durationMs` 使用 `u64`/SQLite INTEGER。
- 后台刷新失败时保留已显示快照，不升级为整页读取失败。

## 验证方式

- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`

## 风险

旧数据库缺列时的 schema 迁移必须在查询前完成。
