# 测试报告

## Production smoke

- First wall time: 45 ms
- Second incremental wall time: 24 ms
- Second recorded discovery duration: 20 ms
- Result: 1 passed
- Target metadata before/after: identical

## Baseline

| Agent Runtime | Expected | Actual | Result |
| --- | --- | --- | --- |
| Claude Code | `config-only` | `config-only` | PASS |
| Codex | `command-available` | `command-available`, `0.145.0` | PASS |
| Kimi CLI | `command-available` | `command-available` | PASS |
| OpenCode | `not-found` | `not-found` | PASS |

## Regression

- Rust normal suite: 7 passed, 1 acceptance smoke ignored.
- React suite: 3 passed.

## 结论

PASS
