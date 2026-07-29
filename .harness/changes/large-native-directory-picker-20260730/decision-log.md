# 决策日志

## 2026-07-30：只通过 Rust 自定义 command 使用 Dialog plugin

官方 Tauri Dialog 文档说明 JavaScript `open` 会把所选路径动态加入 filesystem 与
asset protocol scope，并建议安全要求较高时使用专用 command。本项目只初始化
`tauri-plugin-dialog` Rust 插件，由自定义 command 返回选择结果；不安装
`@tauri-apps/plugin-dialog`，不授予 `dialog:*` 或 `fs:*` capability。

来源：

- `https://v2.tauri.app/plugin/dialog/`
- `https://v2.tauri.app/reference/javascript/dialog/`

## 2026-07-30：保留手工输入且选择后不自动扫描

原生选择是便捷入口，不改变“用户明确列出根目录后再显式启动”的产品边界。取消选择
不改变现有 roots，选择结果只存在于当前页面状态。

## 2026-07-30：固定多 binary 包的桌面打包入口

首次 NSIS 构建显示 Tauri 选中了 `validate-definitions.exe`。在 Cargo package 增加
`default-run = "agent-show"`，并把该条件加入 release audit；重打包确认输出
`agent-show.exe`。这属于安装包正确性修复，不改变 Definition CLI。
