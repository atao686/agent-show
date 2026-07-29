# 测试报告

## 命令

| 命令 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test ... windows_discovery` | PASS | 2 passed |
| `cargo test --manifest-path src-tauri/Cargo.toml` | PASS | 4 passed |

## 用例

| 用例 | 预期 | 实际 | 结果 |
| --- | --- | --- | --- |
| 两个 Codex PATH 目录 | 两实例、首项 selected | 符合 | PASS |
| 重复 PATH 目录 | 不重复 | 符合 | PASS |
| package canary | 只保留 name/version | secret 未进入 detail | PASS |
| `.cmd/.exe` 哨兵 | 不执行 | marker 不存在 | PASS |
| 配置与缺失来源 | 配置保留、缺失隔离 | 符合 | PASS |

## 修复记录

首次 `cargo fmt --check` 只发现格式差异；执行 `cargo fmt` 后重跑通过。
首次命令因会话未加载 `RUSTUP_HOME/CARGO_HOME` 未进入编译，随后显式使用
`D:\dev\rustup` 与 `D:\dev\cargo` 重跑。

## 结论

PASS
