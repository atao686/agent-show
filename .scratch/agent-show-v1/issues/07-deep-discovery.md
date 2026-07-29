# 07 — 可控深度发现

Status: completed

## Outcome

允许用户对选定根目录执行有限并发、可观察、可取消的只读深度发现。

## Scope

- 根目录选择、默认排除和高噪声目录跳过。
- 有界并发、进度事件与取消。
- 候选状态和候选证据。
- 取消后保留上一次完整 Sanitized Snapshot。

## Acceptance

- 进度包含根、处理数、候选数、阶段和结束状态。
- 取消响应及时，不提交半成品快照。
- 扫描前后目标文件哈希一致。
- 不自动执行全盘扫描。

## Dependencies

- 02
- 03
- 04

## Comments

- 2026-07-29：已完成显式根路径、有界 4 worker 遍历、默认排除、不跟随链接、进度/取消和单活动任务生命周期。
- 深度结果只在完整成功时原子替换 Sanitized Snapshot；取消、不可读根或持久化失败均保留上次完整快照。
- 全量门禁：Rust 40 passed / 1 ignored；React 16 passed；fmt、Clippy、typecheck、Rust/前端 build 通过。
- 浏览器运行环境没有可用会话；Harness 已记录 Testing Library、生产构建和静态安全审计替代证据。
