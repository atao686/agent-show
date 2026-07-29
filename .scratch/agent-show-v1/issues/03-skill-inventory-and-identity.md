# 03 — Skill 资产、身份与预览

Status: done

## Outcome

发现并展示 Skill 的 Logical Asset、Asset Occurrence、作用域、Static Validity 和按需预览。

## Scope

- 用户作用域与项目作用域 Skill 位置。
- 基于可靠来源或内容指纹的身份合并。
- 同名不同内容冲突。
- `SKILL.md` 按需、受限路径预览，不写入快照。

## Acceptance

- 不按名称直接合并资产。
- 每个 occurrence 可追溯来源、作用域与指纹。
- 完整 Skill 正文不进入 SQLite。
- 预览不能越出已选择 occurrence。

## Dependencies

- 01
- 02

## Delivery

- Branch: `agent/skill-inventory-preview`
- Harness evidence:
  `.harness/changes/large-skill-inventory-and-preview-20260729/`
- Acceptance machine: 16 logical assets、17 occurrences、0 conflicted assets；
  first 57 ms、incremental 31 ms。
- 完整 `SKILL.md` 正文不进入 SQLite；预览仅接受 occurrence ID。
