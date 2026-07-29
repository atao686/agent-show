# 原生目录选择器摘要

总体状态：delivered

当前功能：None

| Feature | 状态 | 验证 |
| --- | --- | --- |
| 01-rust-native-picker-boundary | delivered | Rust command tests、build |
| 02-deep-discovery-picker-ui | delivered | React 21/21、typecheck、build |
| 03-security-package-hardening | delivered | audit、machine smoke、NSIS、packaged probe |

持续授权：用户已授权官方 `tauri-plugin-dialog` Rust 依赖与完整队列连续实施。
不得新增 JavaScript dialog/fs 权限、自动扫描、外部发布或目录写入。

最终产物：`Agent Show_0.1.0_x64-setup.exe`，3,395,299 bytes，
SHA-256 `1B63F390AD2245648ED7BB012510E39B92E0A38F2132CE2BCB6ED46D496ADA5B`。

已修复打包加固缺口：多 binary Cargo 包现在固定
`default-run = "agent-show"`，避免 Definition 校验 CLI 被误打包。

已知验收限制：当前无可连接浏览器或桌面 UI 自动化后端，未执行原生弹窗的人眼点击；
取消、多选、去重、错误与 busy 行为由 command/React 自动化覆盖。
