# 可控深度发现主计划

## 来源与分类

- 来源：`.scratch/agent-show-v1/issues/07-deep-discovery.md`
- 分类：large / full-stack
- 策略：layered slices
- 状态：delivered
- 授权：2026-07-29 用户在工单06交付后回复“继续”，授权按既定工单顺序合并06并连续实施07。

## 目标

用户只在显式提供根目录后启动只读深度发现；扫描有界、可观察、可取消，并且只有完整成功结果可以替换上次脱敏快照。

## 范围

- 根路径输入、规范化、重复消除和启动前校验。
- 固定上限并发、默认目录排除、不跟随符号链接。
- 进度、取消、候选安装证据和项目级 Skill/MCP 根。
- 单活动扫描 Tauri 生命周期和前端工作流。
- 取消/失败不提交半成品，目标文件不被修改。

## Out of Scope

- 自动全盘扫描、后台/定时扫描、扫描历史。
- 原生目录选择插件或新第三方依赖。
- Agent/MCP 执行、连接、配置修改、符号链接跟随。
- 打包、发布、部署。

## 功能队列

| 顺序 | Feature | 可用切片 | 状态 |
| --- | --- | --- | --- |
| 01 | bounded-traversal-contract | 可独立测试的有界只读遍历器 | delivered |
| 02 | atomic-deep-snapshot | 完成/取消均满足快照原子性 | delivered |
| 03 | tauri-deep-scan-lifecycle | 单任务 start/cancel/progress API | delivered |
| 04 | deep-discovery-ui | 用户可启动、观察并取消扫描 | delivered |
| 05 | hardening-and-delivery | 全量门禁和可追溯交付 | delivered |

## 验证

Rust fixture/边界测试、取消原子性、文件哈希不变、React 交互测试、fmt、Clippy、Rust/前端 test/build、离线资源审计。
