# Deep Discovery Picker UI Tasks

| Task | 目标 | 文件/模块 | 验收/验证 | 依赖 |
| --- | --- | --- | --- | --- |
| T1 | 扩展 SnapshotClient 与 dev fixture | `src/snapshot/` | AC1-AC4；typecheck | Feature 01 |
| T2 | 实现选择、busy、合并、取消与错误 UI | `src/screens/DeepDiscovery.tsx` | AC1-AC5；React tests | T1 |
| T3 | 增加双语文案与响应式样式 | `src/i18n.ts`、`src/styles.css` | AC6；build/interaction | T2 |
| T4 | 增加成功/取消/失败/去重/并发 tests | `src/App.test.tsx` | AC1-AC6 | T1-T3 |
