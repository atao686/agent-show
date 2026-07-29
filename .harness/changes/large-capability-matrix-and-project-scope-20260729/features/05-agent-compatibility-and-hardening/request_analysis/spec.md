# Spec

## 目标

在 Agent 详情补充 compatible-but-not-visible，并完成跨页面验收和交付。

## 范围

- Agent detail 分开显示当前可见、理论兼容但不可见和明确不兼容/未知摘要。
- 全页面术语、键盘、响应式、离线资源与安全回归。
- Harness evidence、wiki 和 issue tracker 回写。

## Out of Scope

- 运行兼容性探测、深度发现、打包和发布。

## Acceptance

1. compatible-but-not-visible 不包含已有 Visibility 的资产。
2. 理论状态始终标注来自 Definition 且未经运行验证。
3. Agent/Matrix/Project 之间追溯一致。
4. 全部 npm/Rust 门禁通过且无远程 UI 资源。
5. 浏览器验收完成；工具环境不支持时记录最强替代证据。

## 验证

前端集成测试、全项目 gates、资源审计与浏览器工作流。

## 风险

术语过载和状态重复，需要保持事实/理论分区。
