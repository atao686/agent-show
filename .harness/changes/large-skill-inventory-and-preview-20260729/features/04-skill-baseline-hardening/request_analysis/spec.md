# 功能 Spec：Skill 基线加固

## 用户目标

在真实安装了多个 Agent 和 Skill 的 Windows 电脑上，应用能快速、稳定且只读地展示结果。

## 用户价值

缺失、损坏或数量较大的 Skill 目录不会让应用卡顿，也不会暴露正文或影响已有 Agent 发现。

## 范围

- 真实用户目录只读 smoke，记录各 Agent occurrence/资产/冲突/validity 数量。
- 验证未显式传入项目根时不扫描项目作用域。
- 复用未变化文件的 size/mtime/fingerprint 元数据，变化时重新计算。
- 完整 Rust、React、Tauri 构建、format、Clippy、test 回归。
- 更新 delivery evidence 和可复用 wiki 知识。

## 不在范围

- 发布安装包、部署、远程 CI 配置。
- 修复真实机器中第三方 Skill 文件。
- 工单 05/06 的完整 UI 和项目工作流。

## 假设

- 真实机器结果是验收基线，不作为跨机器固定产品断言。
- 性能预算沿用快速发现约 3 秒目标。

## 依赖

- `01`、`02`、`03` 全部 delivered。

## 可观察验收标准

- AC1：真实用户目录扫描完成并记录脱敏计数，不输出正文。
- AC2：常见目录缺失、一个损坏 Skill 和一个超限 Skill 不阻断其他结果。
- AC3：未变化文件复用指纹，mtime/size 变化触发重算。
- AC4：正常快速发现总耗时约 3 秒内，并记录实际测量值。
- AC5：Cargo format、Clippy、test/build 与 npm check/test/build 全部退出 0。
- AC6：SQLite 抽查与预览攻击回归继续证明正文不落库且路径不越界。

## 验证方式

执行项目质量门禁、ignored acceptance-machine smoke 和手工最小 UI 冒烟。

## 风险

- 本机 Skill 数量和文件权限随环境变化，证据必须区分环境事实与产品缺陷。
