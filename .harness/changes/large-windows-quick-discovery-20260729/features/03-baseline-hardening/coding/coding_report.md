# 编码报告

## 状态

delivered

## 变更文件

- `src-tauri/tests/acceptance_machine.rs`
- `README.md`
- `.scratch/agent-show-v1/issues/02-real-windows-quick-discovery.md`
- `wiki/project-overview.md`
- `wiki/sources-index.md`
- `wiki/windows-quick-discovery.md`
- Harness 规则与交付证据

## 实施说明

- 新增默认忽略的验收机 production smoke，显式执行真实 Windows source。
- 连续扫描两次，比较所有 evidence/cache 目标的长度、mtime 和 readonly 状态。
- 断言四 Agent 基线和 3 秒性能预算，并打印脱敏 DTO。
- 更新长期知识、README 和本地工单状态。

## 范围纪律

没有修改第三方 Agent 文件、没有发布安装包、没有进入 Skill/MCP/深度发现。

## 偏离计划

无。

## 风险

production smoke 是机器特定断言，因此默认 ignored；普通测试保持跨机器稳定。

## 验证

production smoke 1 passed；全项目 Rust/npm/Tauri 门禁通过。
