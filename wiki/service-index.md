# 服务索引

这是单应用、单仓库项目，不包含独立微服务。

| 模块 | 路径 | 职责 | 仓库边界 | 构建/测试 |
| --- | --- | --- | --- | --- |
| Agent Show desktop | `src/`、`src-tauri/` | 桌面 UI、本机发现、SQLite 快照 | root repository | npm + Cargo |
