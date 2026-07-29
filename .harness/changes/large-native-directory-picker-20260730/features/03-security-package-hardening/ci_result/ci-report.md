# CI Report

- format、Clippy、typecheck、frontend build、Rust build：exit 0。
- release audit：20 frontend files、222 npm licenses、451 Cargo licenses，PASS。
- NSIS bundle：exit 0，明确构建 `target/release/agent-show.exe`。
- packaged probe：exit 0；host 38.78 MiB，idle CPU 0%，remote TCP 0，正常退出。
- 结论：PASS。
