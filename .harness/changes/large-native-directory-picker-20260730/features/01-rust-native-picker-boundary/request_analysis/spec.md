# Rust Native Picker Boundary Spec

## 目标与价值

提供一个最小权限、可由前端调用的原生多目录选择边界，不让 WebView 直接获得 Dialog
或文件系统插件命令。

## 范围

- 新增 `tauri-plugin-dialog = "2"` 并在 desktop builder 初始化。
- 新增应用 command `pick_deep_discovery_roots`。
- command 打开多目录选择器并返回 Windows 路径字符串数组。
- 用户取消返回空数组；内部错误映射为不含路径内容的安全错误。
- capability 保持不含 `dialog:*`、`fs:*`。

## Out of Scope

- React 页面、扫描启动、路径持久化、JavaScript plugin package、目标目录读取或写入。

## 假设与状态

- 当前目标是 Windows desktop；官方插件在 Windows 返回文件系统路径。
- command 只负责选择，不验证或扫描路径；现有 deep-discovery boundary 继续在启动时
  拒绝空、不可读或非法根。
- 多选结果顺序由系统对话框决定。

## 验收标准

1. Rust/Tauri 可在新增依赖后构建，plugin 只初始化一次。
2. `pick_deep_discovery_roots` 注册为应用 command，返回 `Vec<String>`。
3. 取消选择得到空数组，选择结果不触发扫描或持久化。
4. command 错误不包含所选路径或系统错误原文。
5. capability 与 npm dependencies 不增加 dialog/fs 访问。

## 验证

Rust/Tauri compile、command/转换 helper tests、capability/dependency 静态审计。

## 风险

原生对话框难以在无桌面自动化环境中端到端控制；核心契约通过 helper tests、Tauri
构建和后续 UI mock 验证，最终保留人工弹窗步骤。
