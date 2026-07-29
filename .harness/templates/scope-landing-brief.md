# Scope Landing Brief Template

Use the language of the conversation. Keep enum values such as `frontend`, `backend`, `full-stack`, `vertical slices`, and `layered slices` when helpful.

## Chinese

```text
Harness 范围落盘确认

需求分类：
置信度：
项目类型：
拆分策略：
策略理由：
建议变更名称：

影响服务：
-

本次范围：
-

不在本次范围：
-

功能队列：
1. <feature-id>
   目标：
   范围：
   可用切片信号：
   验收信号：
   验证方式：
   依赖：
   风险：
   合并理由：如果合并多个关注点则必填；否则写“无需合并说明”

Backlog / 暂不做：
-

验证方式：
-

请确认是否将此计划落盘到 .harness/changes。落盘计划不会开始实现；实现需要在 Plan Preview Gate 后再次确认，除非你已经明确授权“落盘后继续实现 / 全程执行”。如果你只是确认方案、范围或拆分，我会继续停留在聊天草案阶段；只有你明确回复“确认落盘 / 可以落盘 / 写入 .harness/changes / 创建 Harness 计划文件”后，我才会创建计划文件。
```

For a small change, fill split-only fields with `不需要拆分` and fill the single change boundary under `本次范围`.

## English

```text
Harness Scope Landing Brief

Requirement classification:
Confidence:
Project type:
Split strategy:
Strategy rationale:
Proposed change name:

Affected services:
-

Scope:
-

Out of Scope:
-

Feature queue:
1. <feature-id>
   Goal:
   Scope:
   Usable slice signal:
   Acceptance signal:
   Verification:
   Dependencies:
   Risk:
   Merge rationale: <required if this combines multiple concerns; otherwise "not needed">

Backlog / Not Now:
-

Verification approach:
-

Confirm whether to land this plan into .harness/changes. Landing the plan will not start implementation unless you have explicitly authorized "land and implement" or continuous execution after preview.
If you only confirm the solution, scope, or split, I will stay in chat-draft mode. I will create plan files only after explicit wording such as "confirm landing", "land it", "write it to .harness/changes", or "create the Harness plan files".
```

For a small change, put `not needed` in split-only fields and fill the single change boundary under `Scope`.
