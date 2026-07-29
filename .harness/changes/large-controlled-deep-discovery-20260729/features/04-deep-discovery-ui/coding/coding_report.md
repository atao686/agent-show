# Coding Report

新增独立深度发现页面、根路径输入/去重/删除、运行锁定、进度和取消状态。成功后通过 inventory `reload` 读取已提交快照，不额外触发快速扫描。

前端 client 封装 Tauri start/cancel/event contract；开发 fixture 提供离线模拟。无新依赖。

修复记录：

- 首轮测试发现 label 包裹按钮导致输入框可访问名称错误，改为显式 `htmlFor` 关联。
- 候选计数断言与导航计数冲突，改为在进度面板内作用域查询。
- 终态事件可能早于命令返回，新增 `commandActive`，确保任务真正结束前输入始终锁定。
