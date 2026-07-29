# Unit Test Report

- `cargo test --manifest-path src-tauri/Cargo.toml --test definition_catalog`
- 结果：5 passed / 0 failed。
- 覆盖：内置 Catalog、最小合法定义、schema version、空 Catalog、重复 ID、未知字段、
  shell 化命令、绝对/穿越/通配路径、缺失与不安全 compatibility source。
- 安全断言：错误字符串不包含被拒绝的命令、路径或 URL 原值。
