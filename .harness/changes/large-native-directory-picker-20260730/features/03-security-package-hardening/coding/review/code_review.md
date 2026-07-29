# Code Review

- MUST FIX（已解决）：首次 Tauri build 选择 `validate-definitions.exe`，1.07 MB 安装包
  不是桌面应用。建议固定 Cargo `default-run` 并审计；已实施，重建明确选择
  `agent-show.exe`。
- INFO：capability 仍严格等于 `["core:event:default"]`。
- INFO：生成 schema 列出可用 permission 不代表 capability 已授予。
- 结论：所有 MUST FIX 已解决。
