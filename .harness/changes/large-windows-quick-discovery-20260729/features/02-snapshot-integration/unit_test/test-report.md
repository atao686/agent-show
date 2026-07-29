# 测试报告

## 结果

| 套件 | 结果 | 数量 |
| --- | --- | --- |
| Rust tests | PASS | 7 passed |
| React/Vitest | PASS after repair | 3 passed |
| TypeScript check | PASS | exit 0 |
| Vite build | PASS | exit 0 |

## 覆盖

- 五种 Agent Presence State。
- 多安装、PATH 选中与版本 SQLite round-trip。
- 旧 schema 增加 duration/version。
- 事务失败保留旧快照。
- package record 增量复用。
- 缓存首屏后自动刷新，刷新失败保留缓存。

## 修复记录

首次运行第三个 React 用例时，Vitest DOM 没有在测试间清理，导致找到三个
同名 heading。补充 `afterEach(cleanup)` 后 3/3 通过；产品逻辑没有修改。

## 结论

PASS
