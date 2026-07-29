# Change Impact Brief Template

Use the language of the conversation when an existing `.harness/changes/` plan is being changed.

Keep the brief concise. It is a confirmation artifact, not the final feature specification. Avoid listing full business dictionaries, taxonomy lists, field catalogs, data models, or implementation details before the user confirms the impact.

## Chinese

```text
Harness 需求变更影响确认

输出要求：
- 摘要优先，只写确认决策需要的信息。
- 不要在确认前展开完整业务字典、分类全集、字段清单、数据模型或实现细节。
- 这些细节应在用户确认后写入受影响的 spec.md / tasks.md。

当前计划：
-

新要求：
-

保留不变：
-

发生变化：
-

移出范围：
-

新增范围：
-

受影响的功能切片：
-

需要更新的计划文件：
- master-plan.md
- summary.md
- decision-log.md
- backlog.md
- affected feature spec/tasks

新增风险：
-

是否需要重新拆分：
-

请确认是否按以上变更影响更新 .harness/changes 计划文件。更新计划不会开始实现；更新后会进入 Plan Preview Gate，除非你已经明确授权继续执行且本次变更没有改变范围、风险或功能顺序。
```

## English

```text
Harness Change Impact Brief

Output rules:
- Summary first; include only what is needed for the confirmation decision.
- Do not expand full business dictionaries, taxonomy lists, field catalogs, data models, or implementation details before confirmation.
- Put those details into affected spec.md / tasks.md after the user confirms the impact.

Current plan:
-

New request:
-

Unchanged:
-

Changed:
-

Removed from scope:
-

Added to scope:
-

Affected features:
-

Plan files to update:
- master-plan.md
- summary.md
- decision-log.md
- backlog.md
- affected feature spec/tasks

New risks:
-

Re-splitting needed:
-

Confirm whether to update the .harness/changes plan files with this impact. Updating the plan will not start implementation; after updating, continue to the Plan Preview Gate unless standing authorization applies and the change does not alter scope, risk, or feature order.
```
