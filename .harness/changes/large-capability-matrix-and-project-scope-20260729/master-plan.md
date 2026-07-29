# 能力矩阵与项目作用域主计划

## 来源与分类

- 来源：`.scratch/agent-show-v1/issues/06-capability-matrix-and-project-scope.md`
- 分类：large / full-stack
- 状态：delivered
- 策略：声明式 Compatibility → Rust 关系引擎 → 矩阵 → 项目视图 → Agent 详情与硬化

## 目标

严格区分当前 Visibility 事实与理论 Compatibility，并从矩阵和项目视图追溯 Agent、asset occurrence、scope 与 project。

## 范围

- Agent Definition 声明 Skill 格式和 MCP transport 支持。
- 后端生成 `visible`、`compatible`、`incompatible`、`unknown`。
- 能力矩阵和单元格证据。
- 项目 direct 与 inherited 用户资产。
- Agent compatible-but-not-visible。

## Out of Scope

- 深度发现、手动项目注册、用户编辑 Definition。
- Agent/MCP 执行、连接或运行探测。
- 打包、发布和部署。

## 交付队列

| 顺序 | Feature | 状态 |
| --- | --- | --- |
| 01 | compatibility-definition-contract | delivered |
| 02 | capability-relation-engine | delivered |
| 03 | capability-matrix-ui | delivered |
| 04 | project-effective-assets | delivered |
| 05 | agent-compatibility-and-hardening | delivered |

## 验证

Rust fmt/clippy/test/build、TypeScript check、React tests、Vite build 全部通过。浏览器运行环境没有可用会话，按 Feature 05 delivery evidence 采用替代验收。

## 用户授权

2026-07-29：用户明确授权“确认合并工单05到 main，并落盘后连续实施工单06”。
