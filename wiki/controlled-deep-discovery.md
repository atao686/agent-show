# 可控深度发现

## 用户工作流

用户在“深度发现”页通过 Windows 原生多目录选择器或手工路径显式添加一个或多个根目录，确认后启动扫描。取消选择只返回空结果，不会启动扫描。Agent Show 不枚举磁盘，也不存在空根目录时的全盘扫描 fallback。

扫描进度只包含根路径、已处理条目数、候选数、阶段和终态。用户可取消；同一时间只允许一个活动扫描。

## 遍历边界

- 固定最多 4 个 worker，每批最多 64 个目录。
- 默认跳过 `.git`、`.svn`、`node_modules`、`target` 和常见 Windows 系统目录。
- 不跟随符号链接或 Windows reparse point。
- Agent 候选文件名来自声明式 Agent Definition Catalog。
- 项目根由声明式 project Skill/MCP 路径的首个标记目录或文件识别。

## 快照语义

遍历结果先保存在内存。完成后与快速发现证据及显式项目根的 Skill/MCP 结果汇总，并在一个 SQLite transaction 中以 `deep-discovery` 来源替换快照。

取消、所有根不可读、解析失败或持久化失败都不会提交半成品；前端继续展示上次完整 Sanitized Snapshot。候选路径不等于已确认安装。

## 安全边界

扫描只读取目录项和声明位置，不执行 Agent 或 MCP，不修改目标文件，不持久化 Skill/MCP 正文或秘密。权威实现与测试见 `src-tauri/src/deep.rs`、`src-tauri/tests/deep_discovery.rs` 和 `src-tauri/tests/deep_snapshot.rs`。

原生选择器只在 Rust 侧通过 `tauri-plugin-dialog` 调用，并由专用
`pick_deep_discovery_roots` command 返回路径。前端没有
`@tauri-apps/plugin-dialog`，主窗口也没有 `dialog:*` 或 `fs:*` capability；
选择目录本身不会授予 WebView 通用文件系统访问权。
