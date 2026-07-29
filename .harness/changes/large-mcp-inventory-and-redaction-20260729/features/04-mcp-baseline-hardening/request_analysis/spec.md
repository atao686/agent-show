# MCP 基线加固 Spec

## 目标

在真实 Windows 用户配置和全项目回归下证明 MCP 扫描只读、离线、无泄密且满足性能预算。

## 用户价值

用户可以安全地在装有多个 Agent 的电脑上运行扫描，不担心配置被修改、MCP 被启动或秘密落盘。

## 范围

- 将 MCP 发现接入生产 quick discovery。
- ignored acceptance smoke：真实定义位置、只读元数据、脱敏统计、3 秒预算。
- 重复扫描复用安全缓存；异常配置隔离。
- 全部 Rust/React/Tauri 质量门禁和 durable wiki 写回。

## 不在范围

- 安装包发布、部署、网络测试、UI 视觉验收。

## 假设

- 真机测试只输出计数和安全枚举，不输出 endpoint、路径以外的配置内容。
- 真实配置可能包含未知方言；应产生安全 finding 而非失败整个扫描。

## 依赖

- Features 01-03。

## 验收标准

- AC1：生产 quick discovery 同时持久化 Agent、Skill、MCP 安全快照。
- AC2：真实扫描前后已存在 MCP 配置文件的大小/mtime/哈希不变。
- AC3：真实扫描和增量重复扫描均低于 3 秒。
- AC4：ignored smoke 与全量 Cargo/React/Tauri 门禁通过。
- AC5：最终 SQLite/DTO/test logs 不包含 canary 或已知 fixture secret。
- AC6：wiki 记录 MCP 数据、安全、配置方言和验证边界。

## 验证

- `acceptance_machine` ignored test。
- Cargo fmt/test/Clippy/build；npm check/test/build；Tauri debug no-bundle。

## 风险

- 真机配置不可预测；测试必须不输出原文并对单源失败做隔离。
