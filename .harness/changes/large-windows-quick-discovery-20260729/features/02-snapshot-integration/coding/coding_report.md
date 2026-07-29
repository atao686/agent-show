# 编码报告

## 状态

delivered

## 变更文件

- `src-tauri/src/lib.rs`
- `src-tauri/src/windows.rs`
- `src-tauri/src/desktop.rs`
- `src-tauri/tests/primary_scan_seam.rs`
- `src-tauri/tests/windows_discovery.rs`
- `src/App.tsx`、`src/App.test.tsx`
- `src/snapshot/types.ts`、`src/snapshot/dev-fixture.ts`
- `src/test/setup.ts`

## 实施说明

- production 与 fixture 共用事务性 `persist_discovery`。
- SQLite 增加 `duration_ms`、安装版本和 `discovery_file_cache`，旧 schema
  通过列存在性检查原位迁移。
- package record 以 path/size/mtime 为增量键，未变化时复用已脱敏的
  name/version。
- Tauri command 使用 managed database path 执行真实 Windows 扫描。
- React 先显示缓存，再后台快速发现并查询新快照；刷新失败保留缓存。

## 范围纪律

未新增页面、按钮、Skill/MCP 表或深度发现。缓存只含包名、版本和文件元数据。

## 偏离计划

补充了前端启动自动刷新调用链，这是产品 Spec 已批准但原计划遗漏的连接点。

## 风险

React StrictMode 在开发环境可能触发两次 effect；production 不会，且刷新失败
不会破坏现有快照。

## 验证

- Rust：7 tests passed，Clippy/format passed。
- Frontend：3 tests passed，typecheck/build passed。
- 旧 schema 迁移、事务回滚、五态、缓存复用均有自动化覆盖。
