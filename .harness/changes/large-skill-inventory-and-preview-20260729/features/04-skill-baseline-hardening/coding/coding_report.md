# 编码报告

## 目标

加入可持久复用的 Skill fingerprint cache，并完成真实 Windows 与全项目加固。

## 改动文件

- `src-tauri/src/skills.rs`、`lib.rs`：path/size/mtime fingerprint cache。
- `src-tauri/tests/skill_discovery.rs`：复用与变化失效。
- `src-tauri/tests/acceptance_machine.rs`：真实 Skill 脱敏基线和只读检查。
- `wiki/skill-inventory-and-preview.md`、overview/sources index：知识回写。
- 工单 03：状态与交付证据。

## 范围纪律

未实现项目注册、完整 Skill UI、MCP 或打包发布。

## 修复

全量 Clippy 首次发现 `discover_location` 参数过多；将共享状态收拢到内部
`LocationCollector` 后重新执行，全部通过。一次组合门禁因总时限被终止，
随后按 Rust、npm、Tauri 三组独立重跑并全部通过。

## 风险

mtime/size cache 与现有 package cache 一致；极端情况下内容在保留二者的同时
改变会等待下一次失效信号，预览仍通过 fingerprint 重新校验阻止陈旧正文。
