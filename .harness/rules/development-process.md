# Development Process

## Project Tracker

Product requirements and implementation tickets remain under
`.scratch/agent-show-v1/`. Harness change records link to those sources and add
execution evidence; they do not replace the product specification.

## Requirement Size

Use the small change flow when the requirement is one independently verifiable change.

Use the large change flow when the requirement has multiple features, modules, risks, or acceptance groups.

## Artifact Language

Use the conversation language for user-readable Harness artifacts by default. If the user primarily communicates in Chinese, write headings and descriptions in Chinese for `.harness/changes/**`, root-level `wiki/` documents such as `wiki/project-overview.md`, `wiki/service-index.md`, `wiki/services/*.md`, and user-facing review, verification, delivery, and Plan Preview summaries.

Keep file names, folder names, code identifiers, paths, commands, package names, framework names, API names, and useful enum values in their original technical form. Internal `.harness/rules/`, `.harness/agents/`, and template files may stay English unless the user asks to localize them. This rule changes documentation text, not application code or implementation behavior.

## Microservice Workspace

When this workspace contains multiple service modules, keep one workspace-level Harness and load service context on demand.

- Start from `wiki/project-overview.md` and `wiki/service-index.md`.
- Identify `affected services` before planning implementation.
- Load only affected `wiki/services/<service>.md` files and minimally inspect their code directories.
- Expand to another service only when API contract, shared library, message topic, database, auth, gateway, or deployment evidence requires it.
- Record `affected services` and repository boundaries in chat drafts and landed plans.
- Keep service index files current when a requirement affects an unindexed service or creates a new service.
- Keep Git operations, build/test commands, and evidence scoped to affected service repositories.

## Size Classification Gate

Classify every new requirement before creating `.harness/changes/`.

Small change requires all of these:

- One user-visible outcome.
- One coherent acceptance check.
- One narrow module or bounded code path.
- No data model, architecture, permission, deployment, or workflow change.
- No feature dependency chain.
- Revertible as one unit.

Split as a large change when any of these are true:

- Multiple user-visible outcomes.
- Multiple pages, screens, APIs, roles, workflows, data entities, integrations, or release steps.
- Independent acceptance criteria.
- Scaffolding plus feature work.
- Discovery or foundation work that can be isolated.
- Persistence, permissions, authentication, external API, deployment, or shared architecture changes.
- Too large to review or revert as one unit.

Before landing, output recommendation, rationale, confidence, and either the single boundary or proposed feature queue. Ask the user to confirm or override the classification.

## Change Impact Gate

Use this gate when an existing `.harness/changes/` plan exists and the user requests a requirement change, scope adjustment, renamed product concept, feature queue change, new non-goal, changed technical direction, or replacement of an earlier plan assumption.

Before updating existing change artifacts:

1. Read the active `summary.md`, `master-plan.md` when present, `decision-log.md`, `backlog.md`, and affected feature specs/tasks.
2. Compare the current plan with the new request.
3. Present a change impact brief using `.harness/templates/change-impact-brief.md`.
4. Wait for user confirmation.

The brief must include current plan, new request, unchanged items, changed items, removed scope, added scope, affected features, files to update, new risks, and whether re-splitting is needed.

Keep the brief short, summary-first, and decision-oriented. Do not enumerate full business dictionaries, taxonomy lists, field catalogs, data models, or implementation-level spec details before confirmation; write those details into the affected specs/tasks only after confirmation.

Do not update existing `.harness/changes/` artifacts before confirmation. After updating plan artifacts, continue to the Plan Preview Gate.

## Decomposition-Only Mode

When the user asks to split the requirement first, do not create `.harness/changes/` and do not implement.

Produce the split in chat with:

- Classification and rationale.
- Project type: frontend, backend, full-stack, or unknown.
- Split strategy and strategy rationale.
- Proposed change name.
- Ordered feature IDs.
- Each feature's goal, scope, Out of Scope, dependencies, acceptance signal, verification idea, risk, and usable slice signal.
- Merge rationale for any feature that combines multiple pages, routes, data entities, service boundaries, or user actions.
- Recommended first feature.
- Backlog and not-now items.
- Open questions.

Wait for the user to revise or confirm the split.

## Feature Granularity Gate

Identify project type before splitting:

- Frontend: split by scaffold/theme, layout/navigation, page or route, component group, state/cache, form validation, API client/mock service, responsive/accessibility, browser verification.
- Backend: split by scaffold/config, domain model/schema, API contract, service workflow, repository/persistence, integration adapter, auth/permission/idempotency, observability/error handling, migration, tests/CI.
- Full-stack: choose vertical slices for MVP/user flows or layered slices for risky schema/API foundations, and explain the choice.
- Unknown: ask one clarifying question or choose the safest temporary split.

Default to smaller independently verifiable features.

## Usable Slice Rule

Every feature or change must deliver an independently usable slice: a user-visible workflow, service capability, data capability, integration capability, or explicitly verified technical foundation.

Pure scaffold/foundation work is allowed only when it includes the first runnable or observable loop needed by later work, such as a reachable app shell with navigation, a working API contract with fixture response, a migrated schema with read/write verification, or a service skeleton with build/test/smoke proof.

Do not create an empty shell that requires later "fix layout", "finish wiring", or "polish basics" features before it is usable. Routine edge fixes, visual cleanup, missing empty states, button states, or small behavior corrections required by the current acceptance criteria must be repaired inside the current feature through the Verification Repair Loop.

Use a final `verification` or `hardening` feature only after functional slices are complete. It must unify cross-cutting checks, accessibility/responsive review, regression cleanup, or release evidence; it must not become a catch-all for unfinished acceptance criteria from earlier features.

If a proposed feature needs a later "fix", "polish", or "cleanup" feature before it can be accepted, revise the split before landing or broaden the current feature's acceptance criteria.

A feature should usually be one page, route, visible workflow, data model slice, integration boundary, shared foundation, or final verification/hardening pass.

Split further when a proposed feature contains multiple pages, UI plus persistence plus service work, multiple independently testable actions, multiple data entities, AI/mock integration plus unrelated UI, scaffold plus business behavior, or acceptance criteria that can pass or fail separately.

If a broad feature remains, explain why it cannot be split safely.

## Pre-Landing Confirmation Gate

Before creating a new `.harness/changes/` entry, present the proposed scope in chat and wait for explicit user confirmation.

Confirmation of the direction, solution, feature split, or scope is not permission to write `.harness/changes/`. Landing requires explicit wording such as "confirm landing", "land it", "write it to `.harness/changes`", "create the Harness plan files", "确认落盘", "可以落盘", "写入 `.harness/changes`", or "创建 Harness 计划文件".

The brief must include:

- Requirement size: small or large.
- Project type: frontend, backend, full-stack, or unknown.
- Split strategy and strategy rationale for large changes.
- Change name.
- Scope.
- Out of Scope.
- Feature queue for large changes.
- Merge rationale for any feature that combines multiple pages, routes, data entities, service boundaries, or user actions.
- Verification approach.

Use the exact template in `.harness/templates/scope-landing-brief.md`. Match the conversation language. Do not request landing confirmation unless the template is complete.

Until confirmed, do not create `master-plan.md`, `summary.md`, `spec.md`, `tasks.md`, feature folders, or application code changes.

## Chat Plan Draft Gate

Use this gate when the user asks to see a Harness plan before landing files, asks for a plan first, says not to code, or uses wording like "give me a Harness change plan, let me see it first".

Draft the plan in chat only. Include change name, scope, `Out of Scope`, feature queue or single boundary, files that would be created, backlog, decisions, and verification approach. Keep the draft concise and summary-first; include only what is needed to decide whether to land the plan, and do not expand full feature specs, detailed task lists, field catalogs, data models, or implementation details before landing. Do not create `.harness/changes/`, write planning artifacts, create feature folders, or edit application code.

If the user's reply confirms only the plan, solution, direction, split, or scope, keep treating it as chat-plan approval and ask whether to land. Land files only after explicit landing wording.

## Plan Preview Gate

After creating or updating `.harness/changes/`, stop before application code edits.

Show:

- Created change path.
- `master-plan.md` or `summary.md` overview.
- Feature folders and first feature highlights.
- Backlog and decisions when present.

Ask the user to confirm the landed plan unless standing authorization applies. Only after confirmation or standing authorization may implementation begin.

## Standing Authorization Gate

Use this gate when the user explicitly pre-authorizes continuous execution with wording such as "land and implement", "run the whole queue", "finish it without stopping", "全程执行", "落盘后继续实现", or equivalent.

Standing authorization can satisfy low-risk Harness confirmation pauses only when the classification, scope brief, landed plan preview, and implementation direction match the user's stated goal; the work remains reversible and inside the approved scope; and no destructive migration, external deployment, credential use, irreversible action, new dependency, scope expansion, changed feature order, or materially higher risk appears.

Still present the scope brief and landed plan preview in chat, record the authorization in the active `summary.md` or delivery evidence, then continue automatically instead of asking another proceed question. Pause when a pause condition appears or the user's wording is ambiguous.

## Queue Execution Policy

Do not create arbitrary 3-4 item checkpoints after the user has approved an execution queue.

For one large change with a feature queue, once the user confirms the landed plan and says to start implementation, execute the entire feature queue continuously in order. Report progress and update evidence after each feature, but do not ask for confirmation between features unless a pause condition is met.

For multiple independent changes, default to full continuous execution when the user explicitly says to run all, execute all, finish the queue, or similar. Offer batch checkpoint execution only when the user requests it or there is a concrete risk such as destructive migration, external deployment, irreversible action, unclear dependency between changes, high-risk shared architecture, or explicit user preference.

Even in full continuous execution, each feature or change must pass the Pre-Implementation Alignment Gate, Acceptance Criteria Quality Gate, Verification Repair Loop, evidence recording, and summary update before the next item starts.

## Parallel Subagent Execution Rule

Default to serial feature execution. Use subagents only as controlled implementation workers for features or changes that are truly independent. The main agent remains the Harness owner and owns planning, scope control, integration, final verification, and parent `summary.md` updates.

Eligible for parallel subagents only when each item has its own `spec.md` / `tasks.md`, usable slice signal, independent acceptance criteria, no dependency on another in-progress item, no overlapping write paths, and no destructive migration, external deployment, irreversible operation, or high-risk shared architecture.

Do not parallelize when items touch shared files such as `package.json`, database schema or migrations, global layout, routing registry, shared UI primitives, auth/permission layers, build config, environment config, generated clients, or shared service contracts unless those shared edits have already landed in a prior sequential foundation feature.

Before spawning subagents, assign each worker the exact feature/change id, allowed scope, allowed and forbidden file paths, required evidence outputs, and a rule not to expand scope, edit parent `summary.md`, edit global decisions/backlog, or start another feature. After workers finish, check conflicts, scope drift, missing evidence, failed acceptance criteria, and integration issues; run whole-queue or affected-surface verification before updating the parent `summary.md`.

## Pre-Implementation Alignment Gate

Before coding any feature or small change, run a short alignment check against the landed plan. Confirm the user goal, user-visible outcome, important success/failure/empty/loading/permission/data states, UI/API/data contract expectations, reference sources, verification method, and scope-drift risks are clear enough.

If a gap only clarifies approved scope, update `spec.md`, `tasks.md`, and `summary.md`, then continue. If it changes scope, feature order, product behavior, risk, technical direction, or requires user judgment, pause for the Change Impact Gate or Plan Preview Gate before coding.

## Acceptance Criteria Quality Gate

Before coding any feature or small change, inspect `spec.md` and `tasks.md`. `spec.md` must contain user goal, scope, `Out of Scope`, assumptions, observable pass/fail acceptance criteria, data/state requirements when relevant, important failure/edge/empty states, and verification method. `tasks.md` must map each implementation task to at least one acceptance criterion or verification signal.

Do not implement from vague criteria such as "finish page", "works normally", "support basic interaction", or "connect data". If tightening criteria only clarifies approved scope, update `spec.md`, `tasks.md`, and the parent `summary.md`, then continue. If it changes scope, feature order, product behavior, risk, or technical direction, pause for the Change Impact Gate or Plan Preview Gate before coding.

## Continuous Feature Execution

After the user confirms the landed plan and says to start implementation, execute the entire feature queue continuously in order. Do not ask for confirmation between features.

For each feature, read its `spec.md` and `tasks.md`, apply the Pre-Implementation Alignment Gate, apply the Acceptance Criteria Quality Gate, implement only that feature's scope, run required checks and the Verification Repair Loop until acceptance criteria pass, record evidence in the feature folder, update the parent `summary.md`, and continue to the next feature automatically.

Pause and ask only for missing authority, missing credentials, destructive or irreversible actions, external deployment, required product or technical decisions, scope expansion, plan conflicts, repeated verification failure with no clear fix, or explicit user pause.

## Verification Repair Loop

Verification is iterative. If verification fails or the observed result does not satisfy `spec.md` / `tasks.md`, diagnose the cause, modify only the current feature or small-change scope, re-run checks, update evidence with the failure/fix/result, and repeat until the criteria pass.

Failed checks are not delivery evidence. Do not mark a feature delivered or advance to the next feature while required acceptance criteria are failing. Pause only when criteria are unclear or contradictory, a product or technical decision is required, authority/credentials are missing, a fix would expand scope, irreversible/external deployment action is needed, or repeated repair attempts have a clear diagnosis plus options that require user choice.

## Implementation Quality Overlay

Inside each approved feature, keep implementation simple, surgical, goal-driven, and verifiable. Before coding, identify the smallest change that satisfies the feature's acceptance criteria; reuse existing project patterns; avoid speculative abstractions, unrelated refactors, broad rewrites, premature generalization, and changes outside the current Harness scope.

Document behavior-, data-, API-, security-, or delivery-impacting assumptions in the feature notes instead of guessing silently. If an assumption changes scope, pause under the Continuous Feature Execution pause rules.

`coding_report.md` must record the goal pursued, changed files, why the implementation is intentionally narrow, rejected broader alternatives when relevant, known risks, and the verification run or strongest available substitute.

## Large Change Flow

1. Clarify the total requirement.
2. Split it into independently deliverable features.
3. Get user confirmation on the feature queue.
4. Present the final landing confirmation brief.
5. Create `master-plan.md`, `summary.md`, `backlog.md`, `decision-log.md`, and `features/`.
6. Show the landed change plan and wait for user confirmation to begin implementation.
7. After the user confirms implementation, execute the full feature queue continuously in order unless a pause condition is met.

## Small Change Flow

1. Clarify the single change boundary.
2. Get user confirmation on scope and verification approach.
3. Create a single change folder.
4. Write `spec.md` and `tasks.md`.
5. Show the landed change plan and wait for user confirmation to begin implementation.
6. Implement the scoped change.
7. Verify and document evidence.
8. Update `summary.md`.

## Status Values

Use: `pending`, `analyzing`, `planned`, `implementing`, `verifying`, `delivered`, `blocked`.

## Resume Rule

Resume from files in `.harness/changes/`, not from chat memory.
