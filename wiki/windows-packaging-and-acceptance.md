# Windows 打包与验收

## 发行边界

v1 使用 Tauri NSIS 生成 Windows x64 离线安装器。构建命令为
`npm.cmd run bundle:windows`，产物位于
`src-tauri/target/release/bundle/nsis/`。

应用不配置 updater、tray、后台服务、遥测或远程 UI 资源。主窗口 capability
仅为 `core:event:default`，用于深度发现进度事件；CSP 的 connect 仅允许 Tauri IPC。
Windows 原生目录选择由 Rust 插件和专用 command 承担，不向 WebView 增加 dialog/fs 权限。
`LICENSE` 和 `NOTICE` 作为 bundle resources。
Cargo 包含桌面主程序和 Definition 校验 CLI；`default-run = "agent-show"` 固定
Tauri 打包入口，release audit 会阻止校验 CLI 被误打进安装包。

安装器目前未签名。代码签名、SmartScreen 信誉和 GitHub Release 属于后续发布流程，
不能因为本机 bundle 成功就视为可公开发布。

## 自身缓存

设置页的缓存清理只删除 Agent Show SQLite 中的 snapshot/cache rows。清理与深度扫描
互斥，保留 schema，并写回四个内置 Agent 的 `not-found` 空快照。它不删除数据库文件，
不修改 Agent、Skill 或 MCP 文件，也不自动触发扫描。

## 验收口径

- 当前机器 quick scan：`src-tauri/tests/acceptance_machine.rs`。
- 发行静态审计与依赖 license metadata：`scripts/release-audit.mjs`。
- packaged process CPU、内存、TCP 与退出：`scripts/windows-package-probe.ps1`。

150 MiB idle 预算使用宿主 `agent-show.exe` working set。探针同时报告 WebView2 完整
进程树 working-set 求和与 private bytes。WebView2 使用 Edge 多进程模型，包含浏览器、
renderer、GPU 和其他辅助进程；working-set 求和会重复计入共享页面，因此只作为诊断。

参考：Microsoft WebView2 process model：
`https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model`。
