# 原生目录选择器主计划

## 来源与分类

- 来源：`.scratch/agent-show-v1/issues/10-native-directory-picker.md`
- 分类：large / full-stack Windows desktop
- 策略：layered slices
- 置信度：high
- 状态：delivered
- 授权：2026-07-30 用户明确授权 `tauri-plugin-dialog` 依赖、落盘和连续实现。

## 目标

用最小权限的 Windows 原生目录选择体验替代“只能手工输入”的障碍，同时保持深度发现
由用户显式选择根目录、显式启动、只读且不自动全盘扫描。

## 影响服务与仓库边界

- Agent Show 单体桌面应用：根 Git 仓库中的 Rust/Tauri command、React 深度发现页面、
  capability/release audit 和 Windows bundle。
- 不新增服务或仓库。

## 范围

- 官方 `tauri-plugin-dialog = "2"` Rust 依赖与初始化。
- Rust 自定义 directory-picker command；前端只调用应用 command。
- 多选、取消、失败、busy、去重与手工输入共存的 UI。
- 权限、测试、构建、NSIS 和 packaged-process 回归。

## Out of Scope

- JavaScript dialog 插件包或 `dialog:*` / `fs:*` WebView 权限。
- 自动扫描、默认根、历史目录持久化、目录内容预览或目标写入。
- 代码签名、GitHub Release、移动端或 macOS/Linux 验收。

## 功能队列

| 顺序 | Feature | 可用切片 | 状态 |
| --- | --- | --- | --- |
| 01 | rust-native-picker-boundary | 前端可通过单一应用 command 请求原生多目录选择 | delivered |
| 02 | deep-discovery-picker-ui | 用户可选择、查看、去重并显式扫描所选根 | delivered |
| 03 | security-package-hardening | 最小权限、全量回归与 NSIS 安装包验收闭环 | delivered |

## 依赖与合并理由

`02` 依赖 `01` 的 command 契约；`03` 验证前两项的权限和发布物。队列串行实施。
每项覆盖一个边界、一个用户流程或最终加固，无需合并说明。

## 验证策略

- Rust/Tauri build 验证官方插件和 command 注册。
- React interaction tests 覆盖成功、多选、取消、错误、busy、去重和不自动扫描。
- 静态审计确保无 JavaScript dialog 包、无 dialog/fs capability、无后台行为。
- 全量 Rust/React/typecheck/build/fmt/Clippy/release audit、NSIS bundle 和 packaged probe。
- 原生系统弹窗若无法由当前自动化环境控制，记录可重复人工步骤和最强自动替代证据。
