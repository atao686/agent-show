# Spec

## 目标与价值

为桌面层提供单活动深度扫描的 start/cancel/progress 生命周期，避免重复扫描和不可控后台任务。

## 范围

- `start_deep_discovery(roots)` 异步命令。
- `cancel_deep_discovery()` 幂等命令。
- 单活动任务保护。
- `deep-discovery-progress` 脱敏事件。
- 应用关闭/任务终态清理。

## Out of Scope

- UI、后台驻留、并行多任务、原生 picker。

## 验收标准

1. 空 roots 和重复启动返回可展示的安全错误。
2. cancel 幂等且可触发 cancelled 终态。
3. progress 只包含根、计数、phase、终态和安全 detail。
4. 成功/取消/失败后活动状态清理，可再次启动。

## 验证

Rust 生命周期单元测试、Tauri 编译、前端 client typecheck。
