# CI Report

- `cargo fmt --check`：passed
- Clippy all targets/features `-D warnings`：passed
- `cargo test`：43 passed / 1 ignored
- `cargo build`：passed
- `npm run check`：passed
- `npm test`：18 passed
- `npm run build`：passed
- `npm run audit:release`：20 frontend files、222 npm licenses、437 Cargo licenses，passed
- `npm run bundle:windows`：passed
- `git diff --check`：passed

浏览器 runtime 可初始化，但可用浏览器列表为空；未把截图标为通过证据。

结论：PASS。
