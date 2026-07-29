# Spec

## 目标与价值

提供可独立验证的只读目录遍历核心，使深度扫描不会因大目录失控、界面无反馈或取消无响应。

## 范围

- 一个或多个显式根路径；规范化并去重。
- 默认排除系统/高噪声目录。
- 固定最大 worker 数和每批工作量。
- 不跟随 directory symlink/reparse point。
- 进度包含 roots、processed、candidates、phase、completion/cancellation。
- 协作式取消令牌。

## Out of Scope

- 快照持久化、Tauri、UI、任意文件内容解析。

## 假设

- 缺失或不可读目录作为脱敏 finding/跳过项，不中断其他根。
- candidate 仅按 Definition command filename 匹配；不执行文件。

## 验收标准

1. 未提供根时拒绝启动；不会回退到磁盘根。
2. `.git`、`node_modules`、`target`、Windows 系统目录不进入遍历结果。
3. worker 上限固定且可由测试观察；processed/candidates 单调递增。
4. 取消令牌被设置后在有限批次内返回 cancelled。
5. 扫描前后 fixture 文件内容哈希一致。

## 验证

Rust 单元/集成 fixture tests、并发峰值计数、哈希对比。
