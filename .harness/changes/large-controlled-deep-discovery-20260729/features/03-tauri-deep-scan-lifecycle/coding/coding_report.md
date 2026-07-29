# Coding Report

`DeepScanController` 保证单活动任务并提供幂等 cancel；Tauri 异步命令把阻塞扫描放入 runtime worker，转发 `deep-discovery-progress`，统一发出 failed 终态并在任务/窗口结束时取消或清理。前端 client 增加 start/cancel/listen contract。

无新依赖；事件只包含 roots、计数、phase 和终态布尔值。
