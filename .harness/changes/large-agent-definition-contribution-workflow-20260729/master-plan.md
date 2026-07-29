# Agent Definition 贡献工作流主计划

## 来源与分类

- 来源：`.scratch/agent-show-v1/issues/09-agent-definition-contribution-workflow.md`
- 分类：large / full-stack technical foundation
- 策略：layered slices
- 置信度：high
- 状态：delivered
- 授权：2026-07-29 用户明确“确认合并收尾分支并落盘工单09并开始实现”，授权按既定队列连续实施。

## 目标

建立可由维护者和社区贡献者重复使用的 Agent Definition 贡献合同，使新增 Agent
主要通过声明式数据完成，并在进入产品前自动拒绝结构错误和危险语义。产品用户继续
自动加载随应用发布的内置 Catalog，不承担注册或配置 Definition 的工作。

## 影响服务与仓库边界

- Agent Show 单体桌面应用：根 Git 仓库中的 Rust Definition 领域边界、测试、脚本与文档。
- 不新增服务，不触及 SQLite schema、Tauri 权限或前端运行时页面。

## 范围

- 版本化 JSON Schema 与 Rust 语义校验。
- 可执行的 Definition Catalog 验证命令。
- 贡献者正反例 fixture、测试合同和维护文档。
- 将验证命令写入现有质量门禁和项目知识。

## Out of Scope

- 新增 Gemini CLI 或任何其他 Agent。
- 终端用户导入、自定义、注册或在线下载 Definition。
- 插件市场、在线 Catalog、自动更新、可执行 Definition 代码。
- Windows 代码签名、GitHub Release、安装器发布。

## 功能队列

| 顺序 | Feature | 可用切片 | 状态 |
| --- | --- | --- | --- |
| 01 | definition-schema-contract | Catalog 可按版本化结构和安全语义被权威校验 | delivered |
| 02 | definition-contributor-harness | 贡献者可用一条命令验证 Catalog 与正反例 fixture | delivered |
| 03 | contributor-docs-and-hardening | 新 Agent 贡献步骤、门禁和全量回归形成闭环 | delivered |

## 依赖与合并理由

`02` 依赖 `01` 暴露的权威校验 API；`03` 依赖前两项的真实命令与 fixture。
队列串行实施。每项只覆盖一个技术能力或最终知识/门禁闭环，无需额外合并说明。

## 验证策略

- Rust 单元与集成测试覆盖当前 Catalog、结构错误和危险语义。
- contributor CLI 对有效与无效 fixture 返回稳定退出码和无敏感内容的错误。
- `definitions:check`、Rust 全量测试、fmt、Clippy、TypeScript、React、build 与 release audit 全部通过。
- 静态审查确认 Definition 仍为数据，不执行 Agent、不联网、不读取新增位置。
