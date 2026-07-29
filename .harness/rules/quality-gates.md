# Quality Gates

Update commands during project initialization.

## Commands

On the acceptance machine, if an Orca/PowerShell session does not inherit the
user Rust environment, set `RUSTUP_HOME=D:\dev\rustup`,
`CARGO_HOME=D:\dev\cargo`, and prepend `D:\dev\cargo\bin` to `PATH` for the
command. A tool-discovery failure before compilation is not a code failure, but
the check must be rerun successfully with the documented environment.

- Install: `npm.cmd install`
- Build: `npm.cmd run build` and `cargo build --manifest-path src-tauri/Cargo.toml`
- Lint: `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- Format: `cargo fmt --manifest-path src-tauri/Cargo.toml --check`
- Typecheck: `npm.cmd run check`
- Frontend unit tests: `npm.cmd test`
- Rust unit/integration tests: `cargo test --manifest-path src-tauri/Cargo.toml`
- Agent Definition contract: `npm.cmd run definitions:check`
- Local run: `npm.cmd run tauri dev`
- Release security/license audit: `npm.cmd run audit:release`
- Windows NSIS bundle: `npm.cmd run bundle:windows`
- Packaged process acceptance: `powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/windows-package-probe.ps1`

## Required Evidence

Each feature or small change must record:

- Scope and `Out of Scope`.
- Task list with verification signals.
- Changed files and implementation notes.
- Test/build/lint/CI/manual verification result.
- Delivery evidence when user acceptance needs examples, screenshots, or manual steps.
- Updated `summary.md`.

## CI Pass Rule

All required commands exit `0`; expected test suites execute at least one test; no
required build, format, Clippy, typecheck, or test failure remains.
