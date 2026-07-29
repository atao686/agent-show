# 测试报告

状态：PASS

- Cargo full test：19 passed、0 failed、1 ignored。
- acceptance-machine ignored smoke：1 passed。
- Vitest：4 passed。
- focused incremental test 证明 unchanged reuse，size/content change invalidate。

## 真实机脱敏基线

- 16 Logical Assets
- 17 Asset Occurrences
- 0 Conflicted Assets
- first 57 ms、incremental 31 ms、recorded duration 25 ms
- 前后目标文件 metadata 一致
