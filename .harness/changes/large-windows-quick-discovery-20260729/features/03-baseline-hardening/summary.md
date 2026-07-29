# 功能摘要：本机基线与加固

## 状态

delivered

## 目标

以本机真实扫描和全项目门禁证明工单 02 可交付。

## 范围

本机基线、3 秒预算、只读前后元数据对比、Rust/前端回归与审查。

## 不在范围

改变第三方安装、深度发现、安装包发布。

## 当前阶段

完成。

## 验证证据

production smoke 1 passed；Rust 7、React 3、Tauri debug build 全部通过。

## 风险

机器特定验收测试默认 ignored。

## 下一步

提交并推送 `agent/windows-quick-discovery`。
