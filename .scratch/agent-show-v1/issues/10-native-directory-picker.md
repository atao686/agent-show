# 10 — 原生目录选择器

Status: completed

## Outcome

让用户通过 Windows 原生目录选择器添加一个或多个深度发现根目录，同时保留手工路径
输入与现有只读扫描确认流程。

## Scope

- 新增官方 `tauri-plugin-dialog` Rust 依赖。
- 通过 Rust 自定义 Tauri command 打开原生多目录选择器。
- WebView 不获得 dialog/fs 插件 command 权限。
- 深度发现页面支持选择中、取消、失败、多选、去重和扫描期间禁用。
- 更新自动化测试、权限审计、安装包与验收证据。

## Acceptance

- 用户点击“选择目录”后可选择多个目录并加入现有根目录列表。
- 取消选择不报错、不清空现有根目录、不启动扫描。
- 重复路径按现有 Windows 大小写和分隔符规则去重。
- 手工输入继续可用；选择目录不会自动启动扫描。
- WebView capability 不包含 `dialog:*` 或 `fs:*`，前端不依赖
  `@tauri-apps/plugin-dialog`。
- 不自动扫描磁盘、不保存历史目录、不修改任何所选目录。

## Dependencies

- 07
- 08

## Comments

- 2026-07-30：用户授权 `tauri-plugin-dialog` 依赖、落盘并连续实现。
- 2026-07-30：实现、权限审计、验收机 smoke、NSIS 与 packaged-process 探针通过。
- 2026-07-30：原生弹窗人眼点击因自动化环境无桌面控制能力，保留为可重复人工检查项。
