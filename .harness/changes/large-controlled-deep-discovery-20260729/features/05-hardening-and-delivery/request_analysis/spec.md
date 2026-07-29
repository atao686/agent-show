# Spec

## 目标与价值

完成性能、安全、跨页面回归和可恢复交付证据，确保深度扫描不会让机器失控或破坏既有快照。

## 范围

- 并发峰值、排除、取消、哈希、快照和 secret regression。
- 全量 Rust/npm gates、离线资源审计、浏览器或最强替代验收。
- Harness、wiki 和 issue tracker 回写。

## Out of Scope

- 打包、发布、部署、自动全盘扫描。

## 验收标准

1. 所有工单07 acceptance 有自动化证据。
2. Rust/npm 全量门禁通过。
3. 无远程 UI 资源、Agent/MCP 执行、目标文件写入。
4. 浏览器验收完成；环境不支持时明确记录替代证据。
5. 工单、Harness 和 durable wiki 状态一致。

## 验证

全项目 gates、静态审计、交付 evidence。
