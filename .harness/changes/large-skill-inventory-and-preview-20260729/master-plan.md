# Skill 资产、身份与预览主计划

## 需求

实施 `.scratch/agent-show-v1/issues/03-skill-inventory-and-identity.md`。

## 目标

只读发现用户作用域和显式项目作用域中的 Skill，建立可追溯的逻辑资产、
发现实例、可见关系、静态有效性和同名冲突，并提供不会越出所选发现实例的
`SKILL.md` 按需预览。

## 范围

- 四个内置 Agent Definition 声明的用户作用域 Skill 位置。
- 仅由调用方显式提供项目根目录时扫描项目作用域位置，不把进程 CWD 当作项目。
- 以可靠来源或 SHA-256 内容指纹建立 Logical Asset 身份，绝不按名称直接合并。
- 保存 Asset Occurrence、Scope、Visibility、Static Validity 和 Name Conflict。
- SQLite 只保存脱敏元数据和指纹，不保存完整 `SKILL.md` 正文。
- 通过 occurrence ID 受限、按需预览 `SKILL.md`。
- 为当前 UI 提供 Skill inventory DTO 和最小可访问预览入口。

## 不在范围

- 工单 05 的完整 Skill 列表、详情、筛选和最终视觉体验。
- 工单 06 的项目注册、切换、继承视图和能力矩阵。
- Skill 安装、修改、删除、启用或禁用。
- MCP、Gemini CLI、全盘扫描、联网或运行 Agent。

## 功能队列

| 顺序 | 功能 | 目标 | 可用切片信号 | 状态 |
| --- | --- | --- | --- | --- |
| 01 | skill-occurrence-discovery | 发现并验证用户级和显式项目级 Skill occurrence | 受控 fixture 与真实用户目录都能产出可追溯 occurrence | delivered |
| 02 | skill-identity-and-snapshot | 建立身份、冲突、关系和 SQLite 快照 | 同内容安全归并、同名异内容分离且正文不落库 | delivered |
| 03 | bounded-skill-preview | 通过 occurrence ID 安全预览 `SKILL.md` | 前端能查询 Skill 并打开受限正文预览 | delivered |
| 04 | skill-baseline-hardening | 完成真实机器、性能、安全和全项目回归 | 异常目录隔离且全部质量门禁通过 | delivered |

## 跨功能依赖

`02` 依赖 `01` 的 occurrence 契约；`03` 依赖 `02` 的持久化身份；`04`
验证前三项形成的完整路径。因此使用 layered slices 串行执行。

## 验证策略

- Rust 单元/集成测试覆盖发现、指纹、归并、冲突、SQLite 与预览边界。
- SQLite 查询证明完整正文没有持久化。
- 路径穿越、符号链接/重解析目标、文件变化和大小上限测试。
- React 单元测试、TypeScript 检查、生产构建。
- Cargo format、Clippy、test、build 与 Windows 真实目录只读 smoke。

## 用户确认

2026-07-29：用户明确回复“确认落盘并继续实施工单03”，授权计划落盘并在
已确认范围、顺序和风险不变时连续实施。范围确认中已明确允许新增轻量纯 Rust
`sha2` 依赖用于稳定的 SHA-256 内容指纹。
