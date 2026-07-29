# 功能 Spec：本机基线与加固

## 用户目标

确认真实扫描在当前 Windows 电脑上准确、快速且不会干扰现有 Agent。

## 用户价值

用户可以放心刷新本机资产视图，不担心启动程序、改配置或让电脑明显卡顿。

## 范围

- 运行 production 快速发现并报告四个内置 Agent 的 Presence State。
- 对扫描目标做前后安全元数据对比，确认无写入。
- 记录扫描耗时，并以正常基线约 3 秒为预算。
- 执行 Rust/TypeScript 全量测试、构建、格式和 Clippy。
- 完成独立自审并修复 MUST FIX。

## 不在范围

- 强行把机器状态改成 Spec 预期。
- 性能压力测试、深度发现或安装包发布。

## 假设

- 本机基线预期为 Codex/Kimi CLI `command-available`、Claude Code
  `config-only`、OpenCode `not-found`；若环境已变化，报告真实证据而不伪造。

## 依赖

- `01-windows-evidence-sources`
- `02-snapshot-integration`

## 可观察验收标准

- AC1：真实扫描完成并输出四个 Agent 的状态、安装和证据摘要。
- AC2：正常快速发现耗时不超过 3 秒；若机器 I/O 异常，记录实测与原因。
- AC3：扫描前后目标文件内容和元数据无应用写入变化。
- AC4：Rust tests/build/fmt/clippy 与 npm tests/check/build 全部通过。
- AC5：代码审查无未解决 MUST FIX，且实现未进入 Skill/MCP/深度发现范围。

## 失败与边缘状态

- 本机基线变化作为环境证据报告；只有推导与证据不一致才是实现失败。
- 权限受限路径不能阻断整体扫描。

## 验证方式

执行 production smoke helper、Cargo 全门禁与 npm 全门禁，证据写入本功能目录。

## 风险

单机性能数字不能代表所有 Windows 设备，只作为 v1 接受机基线。
