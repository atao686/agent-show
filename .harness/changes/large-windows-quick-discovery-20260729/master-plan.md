# Windows 快速发现主计划

## 需求

实施 `.scratch/agent-show-v1/issues/02-real-windows-quick-discovery.md`。

## 目标

让 Agent Show 使用真实、只读的 Windows 高置信度证据，在约 3 秒内发现四个
内置 Agent 运行时，并把可追溯结果写入现有 SQLite 扫描快照。

## 范围

- PATH 命令解析、多个运行时安装实例与当前 PATH 命中标记。
- 声明式标准配置位置和可信安装记录的安全元数据读取。
- 五种 Agent Presence State 的确定性推导。
- 增量文件元数据复用、扫描耗时记录和 Tauri command 接入。
- fixture 边界、Windows 适配器、本机基线与性能验证。

## 不在范围

- Skill/MCP 发现和解析。
- 深度发现、注册表全量枚举或自动全盘扫描。
- 执行 Agent、读取配置正文、修改任何目标文件或联网。
- 前端页面重构、安装包发布。

## 功能队列

| 顺序 | 功能 | 目标 | 验收信号 | 状态 |
| --- | --- | --- | --- | --- |
| 01 | windows-evidence-sources | 建立可测试的只读 Windows 证据适配器 | 多 PATH 实例、配置与安装证据均可追溯且不执行 Agent | delivered |
| 02 | snapshot-integration | 将真实证据接入五态推导、SQLite 和 Tauri command | 快速发现后查询到完整、带耗时的扫描快照 | delivered |
| 03 | baseline-hardening | 验证安全性、本机基线、性能和全项目回归 | 四 Agent 基线符合 Spec，正常扫描约 3 秒内完成，全部门禁通过 | delivered |

## 跨功能依赖

`02` 依赖 `01` 的证据契约；`03` 依赖前两项形成完整 production 路径。

## 风险

- Windows PATH 可能包含不存在、重复或权限受限的目录。
- npm/cmd shim、原生 exe 和便携安装的路径形态不同。
- 本机环境变化可能使基线与 Spec 不一致；必须区分产品缺陷与环境变化。
- 不能为了版本号执行任何 Agent 命令。

## 用户确认

2026-07-29：用户明确回复“采用 Harness 并继续实施工单 02”，授权落盘并在
范围、顺序和风险不变时连续实施。
