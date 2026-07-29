# Spec

## 目标与价值

把完整深度扫描结果转换为候选 Agent 证据和项目资产，同时保证取消/失败不改变上次完整快照。

## 范围

- candidate path 转为 `candidate-path` evidence。
- 从根目录识别项目级 Skill/MCP 声明位置并复用现有解析器。
- 完成后以 `deep-discovery` source 原子替换快照。
- 取消/失败跳过持久化。

## Out of Scope

- Tauri 任务管理、UI、运行候选程序。

## 验收标准

1. 候选证据派生 `candidate` presence，但不成为 installation。
2. 项目资产保留 projectRoot/scope/agent visibility。
3. 成功快照 source 为 `deep-discovery`。
4. 取消和受控失败后，scannedAt/source/资产仍等于旧快照。
5. 快照及数据库不包含文件正文或 secret。

## 验证

完整 discovery-to-snapshot fixture、取消前后 DTO/数据库断言。
