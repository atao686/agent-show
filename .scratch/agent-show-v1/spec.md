# Agent Show v1 — 本机 Agent 资产浏览器

Status: ready-for-agent

## Problem Statement

用户在同一台电脑上安装或使用 Claude Code、Codex、Kimi CLI、OpenCode 等多个 Agent 运行时后，很难回答三个基础问题：本机到底有哪些 Agent、每个 Agent 当前能看到哪些 Skill/MCP Server、这些能力在哪个用户或项目作用域中成立。

现有工具往往偏向 Provider 切换、配置同步或会话运行。它们无法稳定呈现“程序可执行、只剩配置、非标准位置候选”等不同存在证据，也容易把同名资产错误合并，把理论兼容误报为当前可见，或在展示 MCP 配置时暴露秘密。用户需要一个只读、离线、可追溯的本机资产视图，而不是另一个会修改配置或运行 Agent 的管理器。

## Solution

构建 Agent Show：一款 Windows-first、完全离线、只读的 Tauri 桌面应用。

应用自动加载内置 Agent 定义目录，通过默认快速发现和用户主动发起的深度发现，识别 Claude Code、Codex、Kimi CLI、OpenCode 的运行时安装实例、配置证据、Skill 和 MCP Server。系统将逻辑资产、发现实例和可见关系分开建模，同时保留用户作用域与项目作用域。

首页采用已选定的 UI 原型 A“Agent 指挥台”：首先展示四个 Agent 的存在状态、安装位置、资产数量和注意事项。独立能力矩阵严格区分当前可见、理论兼容、明确不兼容和未知。Skill 可以按需只读预览 `SKILL.md`；MCP 只提供在 Rust 后端完成秘密移除后的脱敏摘要。

应用使用本机 SQLite 保存脱敏扫描快照，以便快速启动和增量刷新。首版不执行 Agent、不启动或连接 MCP、不修改目标配置、不驻留后台，也不主动建立任何网络连接。

## User Stories

1. As an Agent CLI user, I want to open Agent Show and immediately see the last scan snapshot, so that I do not wait for a full rescan before understanding my machine.
2. As an Agent CLI user, I want the snapshot timestamp and freshness to be visible, so that I know whether I am looking at current or cached evidence.
3. As an Agent CLI user, I want a quick discovery to run automatically after launch, so that changed installations and configurations are refreshed without manual setup.
4. As an Agent CLI user, I want Claude Code, Codex, Kimi CLI, and OpenCode represented even when some are not found, so that absence is explicit rather than ambiguous.
5. As an Agent CLI user, I want each Agent 运行时 to show an evidence-based Agent 存在状态, so that “configured” is not confused with “installed and runnable”.
6. As an Agent CLI user, I want to distinguish 命令可用, 发现安装, 仅有配置, 候选项, and 未发现, so that I understand the strength of each discovery result.
7. As an Agent CLI user, I want every Agent state to link back to 发现证据, so that I can verify why the application reached that conclusion.
8. As an Agent CLI user, I want all 运行时安装实例 for the same Agent to be listed, so that parallel npm, portable, or bundled installations are not silently collapsed.
9. As an Agent CLI user, I want the PATH-resolved installation instance identified, so that I know which executable the shell currently invokes.
10. As a privacy-conscious user, I want Agent Show to avoid running Agent commands during discovery, so that scanning cannot trigger first-run initialization, updates, or login flows.
11. As an Agent CLI user, I want quick discovery to inspect high-confidence standard evidence sources, so that most installations are found within a few seconds.
12. As an Agent CLI user, I want to start a deep discovery against a chosen drive or directory, so that portable or non-standard installations can still be found.
13. As an Agent CLI user, I want deep discovery to show progress, so that a long filesystem scan never appears frozen.
14. As an Agent CLI user, I want to cancel deep discovery immediately, so that I stay in control of disk activity.
15. As a performance-conscious user, I want deep discovery to limit concurrency and skip system and high-noise directories, so that the scan does not make the computer sluggish.
16. As an Agent CLI user, I want discovered Skill assets listed by logical identity, so that copies of the same capability can be understood together.
17. As an Agent CLI user, I want every Skill to show its 发现实例, source location, scope, fingerprint, and 静态有效性, so that I can trace what the Agent actually sees.
18. As an Agent CLI user, I want to preview a Skill’s `SKILL.md` on demand, so that I can understand what the capability is intended to do.
19. As an Agent CLI user, I want MCP Server assets listed by logical identity, so that the same service configured for multiple Agents is understandable.
20. As an Agent CLI user, I want MCP details shown as a 脱敏摘要, so that I can identify transport, command, URL origin, source, and scope without exposing secrets.
21. As a security-conscious user, I want MCP environment variable names visible but all values hidden, so that configuration shape is understandable without leaking credentials.
22. As a security-conscious user, I want URL userinfo, query strings, fragments, and secret-like arguments removed before data reaches the frontend, so that frontend inspection cannot recover credentials.
23. As a security-conscious user, I want raw MCP configuration excluded from logs and SQLite, so that the application does not become a second secret store.
24. As an Agent CLI user, I want identical asset instances merged only when reliable origin or content evidence agrees, so that consolidation is trustworthy.
25. As an Agent CLI user, I want same-name, different-content assets displayed as a 同名冲突, so that one capability is never mistaken for another.
26. As an Agent CLI user, I want both 用户作用域 and 项目作用域 represented, so that global and project-only capabilities are not conflated.
27. As an Agent CLI user, I want a project view to include project-specific assets and inherited user-scope assets, so that I understand the effective capability set in that project.
28. As an Agent CLI user, I want each 可见关系 to name its Agent, asset occurrence, and scope, so that every matrix result is traceable.
29. As an Agent CLI user, I want 当前可见 and 兼容性 to be separate concepts, so that configured facts are not confused with theoretical support.
30. As an Agent CLI user, I want the capability matrix to distinguish 当前可见, 理论兼容, 明确不兼容, and 未知, so that each cell communicates the correct certainty.
31. As an Agent CLI user, I want to inspect an Agent-first home page, so that the application initially answers which Agents exist rather than opening on a large matrix.
32. As an Agent CLI user, I want each Agent card to summarize status, installations, Skill count, MCP count, project count, and warnings, so that I can prioritize investigation.
33. As an Agent CLI user, I want an attention summary for conflicts, config-only Agents, and invalid assets, so that important anomalies are not buried.
34. As an Agent CLI user, I want an Agent detail view for evidence, scope, visible assets, and compatible-but-not-visible assets, so that I can drill into one runtime.
35. As an Agent CLI user, I want dedicated Skill and MCP lists, so that I can browse assets without starting from a specific Agent.
36. As an Agent CLI user, I want an independent capability matrix, so that cross-Agent relationships remain available without dominating the home page.
37. As an Agent CLI user, I want Skill and MCP structures labeled 有效, 警告, 无效, or 无法判断, so that parse and completeness problems are visible.
38. As an Agent CLI user, I want 静态有效性 to avoid implying runtime health, so that an untested MCP is not presented as online or working.
39. As a privacy-conscious user, I want the application to remain completely offline, so that local inventory data cannot be uploaded.
40. As a privacy-conscious user, I want all fonts, icons, and interface resources bundled locally, so that opening the application does not contact a CDN.
41. As a privacy-conscious user, I want no telemetry, crash upload, automatic update check, or online definition catalog in v1, so that network silence is auditable.
42. As an Agent CLI user, I want a local 脱敏扫描快照, so that deep discovery results survive application restarts without persisting raw configuration.
43. As an Agent CLI user, I want to clear Agent Show’s own cache, so that I can remove its local index without touching Agent files.
44. As an Agent CLI user, I want changed files incrementally refreshed instead of fully rehashed, so that routine scans remain fast.
45. As an Agent CLI user, I want large asset lists virtualized, so that hundreds or thousands of assets do not freeze the interface.
46. As a Windows user, I want the application to close completely when its window closes, so that it does not consume resources in the tray or background.
47. As a Chinese-speaking user, I want a complete Simplified Chinese interface, so that states and warnings are immediately understandable.
48. As an English-speaking user, I want a complete English interface, so that the open-source application is usable outside the initial environment.
49. As a bilingual user, I want the default language to follow Windows and remain locally switchable, so that I can use my preferred terminology without a network request.
50. As an end user, I want built-in Agent 定义 loaded automatically, so that I never have to register supported Agents or provide their installation paths.
51. As an end user, I want new supported Agents to arrive with future application releases, so that recognition knowledge is maintained by the project rather than by every user.
52. As a project maintainer, I want simple Agent recognition knowledge expressed declaratively, so that new runtimes can be added without rewriting the discovery engine.
53. As a project maintainer, I want Agent Definition packages prohibited from carrying executable code, so that extensibility does not create a remote-code execution mechanism.
54. As a contributor, I want a documented Agent Definition schema and fixture contract, so that I can add a new Agent with evidence-backed tests.
55. As a contributor, I want public behavior tested at the full scan-to-snapshot boundary, so that internal refactors do not invalidate valuable tests.
56. As a contributor, I want the project licensed under Apache-2.0, so that contribution, commercial use, redistribution, and patent terms are explicit.

## Implementation Decisions

- The product is a Tauri 2 desktop application with a Rust backend and a React + TypeScript + Vite frontend.
- The first release officially supports Windows. Platform-specific discovery is isolated behind an adapter boundary so future macOS/Linux support does not contaminate the domain model.
- The first release includes built-in Agent Definitions for Claude Code, OpenAI Codex, Kimi CLI, and OpenCode. Gemini CLI and editor/plugin Agents are excluded.
- Agent Definitions are declarative data maintained by the project. They describe executable candidates, trusted evidence locations, config/asset locations, supported Skill formats, supported MCP transports, and parsers. They cannot contain executable code.
- A generic discovery orchestrator coordinates quick and deep discovery. Quick discovery uses bounded, high-confidence sources; deep discovery traverses user-selected roots with exclusions, bounded concurrency, progress reporting, and cancellation.
- Discovery never executes an Agent command. Versions are reported only when available from package records or safe file metadata; otherwise the version is unknown.
- Agent 运行时 and 运行时安装实例 are separate records. A runtime may own multiple installations, and one installation may be identified as the current PATH resolution.
- Agent 存在状态 is derived from retained 发现证据 and uses exactly five externally visible values: 命令可用, 发现安装, 仅有配置, 候选项, 未发现.
- Skill and MCP Server are modeled as 逻辑资产. A separate 发现实例 represents each concrete file or configuration occurrence.
- Identity resolution never merges assets by name alone. Reliable source identity or content fingerprints are required. Same-name assets with different or insufficient identity evidence become a 同名冲突.
- 可见关系 joins an Agent runtime, an asset occurrence, and a 用户作用域 or 项目作用域.
- 兼容性 comes from the Agent Definition Catalog and is kept separate from discovered 可见关系.
- The capability matrix exposes exactly four relation states: 当前可见, 理论兼容, 明确不兼容, 未知.
- Static parsers assign exactly four 静态有效性 states: 有效, 警告, 无效, 无法判断. No static result may be labeled healthy, online, or runnable.
- Skill details may load and render `SKILL.md` on demand. The complete Skill body is not stored in the scan snapshot.
- MCP configuration is normalized into a 脱敏摘要 in the Rust backend before it crosses the Tauri command boundary.
- Environment variable values, URL userinfo/query/fragment, and secret-like arguments are removed before frontend serialization. Raw secrets are forbidden from frontend payloads, logs, and persistence.
- SQLite is the only v1 snapshot store. Rust owns database access, transactions, migrations, and sanitization.
- The SQLite schema represents Agent runtimes, runtime installations, discovery evidence, projects, logical assets, asset occurrences, visibility relations, compatibility declarations, conflicts, validity findings, and scan metadata.
- Frontend queries receive purpose-specific sanitized data transfer objects; the frontend does not read the filesystem, registry, package manager data, raw configs, or SQLite directly.
- The Tauri interface exposes only read-oriented snapshot queries, quick discovery, deep discovery start/cancel/progress, on-demand Skill preview, and clearing Agent Show’s own cache.
- Deep discovery progress is streamed as application events and carries roots, processed count, candidate count, current phase, completion state, and cancellation state without exposing secret content.
- The application does not provide a localhost HTTP API, SSR process, tray resident process, or background service.
- The application is offline-only. Network capabilities, remote resources, telemetry, auto-update, crash upload, and online Agent Definition updates are absent from v1.
- The default UI is based on prototype A, “Agent 指挥台”: a persistent navigation rail, Agent-first summary cards, an attention panel, and a selected Agent evidence table.
- The capability matrix, Skill list, MCP list, project view, and Agent detail remain separate application surfaces.
- Prototype code is a primary design reference only. Production UI must be rewritten with production state management, accessibility, error behavior, i18n, and tests rather than promoted directly.
- The interface ships Simplified Chinese and English resources, defaults to the Windows language, and permits an offline local switch.
- The application uses local UI assets only. No remote fonts, icons, or CDN content are allowed.
- The application closes when the main window closes. There is no tray behavior in v1.
- The target performance budget on the acceptance machine is: cached content visible in roughly 0.5 seconds, normal quick refresh in roughly 3 seconds, idle CPU near zero, and idle memory approximately no more than 150 MB.
- Apache License 2.0 governs original project code and project-maintained Agent Definitions. Release artifacts include the required license and applicable attribution notices.
- The initial development and acceptance environment is the current Windows machine. Public Windows installers are produced only after the acceptance baseline passes.

## Testing Decisions

- The primary test seam is the complete read-only discovery-to-snapshot application boundary: provide controlled Windows discovery evidence, execute the scan pipeline, persist to a temporary SQLite database, and query the sanitized snapshot exposed to the frontend.
- Tests assert external behavior and durable domain outputs rather than private parser functions, SQL statements, React component internals, or incidental call sequences.
- The primary seam uses fixture-backed implementations of Windows filesystem, PATH, package record, registry, and configuration evidence. Production discovery sources and fixtures obey the same read-only evidence contract.
- The primary seam covers all five Agent presence states, multiple runtime installations, PATH selection, version evidence, and the rule that no Agent process is executed.
- The primary seam covers logical asset identity, occurrence retention, reliable deduplication, same-name conflicts, user/project scopes, and visibility relations.
- The primary seam covers all four compatibility matrix states and all four static validity states.
- The primary seam includes secret canaries in environment variables, URLs, arguments, and malformed config fields; canaries must be absent from frontend DTOs, logs captured by the test harness, and SQLite contents.
- The primary seam snapshots target file hashes before and after quick/deep discovery and asserts no target file content, metadata intentionally under application control, or Agent configuration is modified.
- Deep discovery tests exercise progress, bounded work, default exclusions, cancellation, and recovery of the last completed sanitized snapshot.
- SQLite migration tests open each supported historical schema fixture and verify migration to the current sanitized model without raw-secret columns.
- Skill preview tests verify that content is loaded on demand, is not persisted, and cannot escape the selected Skill occurrence.
- A small number of UI end-to-end tests cover the prototype-A production flow: cached Agent cards render, refresh status updates, Agent selection reveals evidence, attention items link to the right detail, matrix state labels are distinguishable, language switching works, and deep discovery can be cancelled.
- UI tests use accessible roles and visible text as their seam rather than CSS class names or component structure.
- Performance acceptance is measured on the agreed Windows machine with a representative large fixture: cached first content, quick scan duration, deep scan responsiveness, idle CPU, idle memory, and large-list interaction.
- Offline acceptance runs the packaged application with network access denied and verifies that all core flows remain functional and no connection attempts are observed.
- Prior art is limited to the throwaway UI prototype and the current machine inventory; there is no production test suite to preserve. New tests should therefore concentrate at the primary application boundary instead of creating many low-level seams.
- The acceptance baseline must identify Codex and Kimi CLI as 命令可用, Claude Code as 仅有配置, and OpenCode as 未发现 on the current machine.

## Out of Scope

- Modifying, enabling, disabling, syncing, installing, uninstalling, upgrading, or repairing Agent, Skill, or MCP configuration
- Starting, hosting, invoking, or probing Agent runtimes or MCP Servers
- Runtime health checks, online status, authentication tests, or paid API calls
- Agent sessions, terminal emulation, history, worktrees, orchestration, delegation, or status monitoring
- Agent Profile, reviewer, planner, subagent, or persona management
- Provider, model, account, Prompt, Command, Hook, Plugin, Rule, API key, or Token management
- Gemini CLI
- Cursor, Windsurf, Cline, Roo Code, GitHub Copilot, and other editor/plugin Agents
- macOS and Linux production support
- Automatic whole-disk scanning
- Automatic update checks or online Agent Definition Catalog updates
- Telemetry, analytics, crash upload, cloud sync, accounts, teams, or remote storage
- Remote fonts, icons, scripts, styles, or CDN dependencies
- JSON import/export
- Tray residence and background services
- Public installer release before the local acceptance baseline passes
- Promoting throwaway prototype source directly into production

## Further Notes

- Product working name: **Agent Show**
- English subtitle: **Local Agent Asset Explorer**
- Chinese subtitle: **本机 Agent 资产浏览器**
- UI direction: prototype A, **Agent 指挥台**, is the provisional winner.
- The repository uses the domain glossary terms and the accepted ADRs as normative language and architectural constraints.
- The full comparison prototype remains a throwaway primary source until the repository is initialized with Git, at which point it should be archived on a dedicated prototype branch and referenced from the implementation issue.
- The project is currently configured with a local Markdown Issue Tracker because no Git remote exists. If a GitHub repository is later created, tracker configuration should be switched before publishing new specs or implementation issues.
- The spec is intentionally implementation-ready but does not decompose work into tickets; ticketing is a separate follow-on step.
