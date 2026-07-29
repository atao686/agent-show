# Coding Standards

Update this file from existing project conventions.

## General

- Prefer existing patterns, helpers, and architecture boundaries.
- Keep changes scoped to the active feature.
- Avoid new dependencies unless explicitly approved.
- Avoid unrelated refactors.
- Add comments only where they explain non-obvious behavior.

## Project-Specific Rules

- Language/runtime: Rust 2024 and React 19 with TypeScript.
- Formatting: `cargo fmt --check` and the existing TypeScript compiler configuration.
- Error handling: return `AgentShowError` across the Rust library boundary; map to sanitized strings only in Tauri commands.
- Logging: discovery must not log raw configuration or secret-bearing content.
- Data types and units: durations use milliseconds in DTOs and `std::time::Duration` internally.
- API compatibility: preserve camelCase serialized DTO fields and kebab-case enum values.
- Security expectations: filesystem/package evidence is read-only; never spawn an Agent process, write scanned paths, or access the network.

## Out Of Scope

Do not implement deferred backlog items during the current feature unless the user confirms a scope change.
