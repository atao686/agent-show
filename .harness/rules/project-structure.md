# Project Structure

## Source Layout

- Application source: `src/`（React/TypeScript）与 `src-tauri/src/`（Rust/Tauri）
- Tests: `src/*.test.tsx` 与 `src-tauri/tests/`
- Configuration: `package.json`、`vite.config.ts`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`
- Agent Definition Catalog: `src-tauri/definitions/agents.json`
- Scripts: `scripts/`
- Documentation: `docs/`、`CONTEXT.md`、`.scratch/agent-show-v1/`
- Project knowledge base: root-level `wiki/`
- Harness execution control plane: `.harness/`

Keep `wiki/` as a sibling of `.harness/`, not inside it. Use `.harness/` for agents, rules, changes, verification, delivery evidence, backlog, and decisions. Use `wiki/` for long-lived project context, product/domain language, architecture notes, business rules, and project overview.

For multi-service workspaces, use `wiki/service-index.md` as the short service index and `wiki/services/<service>.md` for per-service notes. Load service notes on demand based on affected services instead of reading every service by default.

## Ownership Boundaries

- Core domain: `src-tauri/src/lib.rs`
- Platform discovery: `src-tauri/src/windows.rs`（Windows-only adapter）
- API/UI layer: `src-tauri/src/desktop.rs`、`src/`
- Infrastructure: Rust-owned SQLite snapshot repository
- Shared utilities: keep platform-independent types in the Rust library boundary

## Service Boundaries

- Workspace type: single app
- Service index: `wiki/service-index.md`
- Per-service notes: `wiki/services/`
- Repository boundaries: record whether services are in the root Git repository or nested repositories.

## Navigation Notes

- `src-tauri/src/lib.rs` is the public discovery-to-snapshot boundary.
- `src-tauri/src/desktop.rs` owns Tauri commands and application data paths.
- `src-tauri/gen/` and `src-tauri/target/` are generated outputs; do not hand-edit them.
- Discovery is read-only and offline. Never execute Agent commands or persist raw configuration.
