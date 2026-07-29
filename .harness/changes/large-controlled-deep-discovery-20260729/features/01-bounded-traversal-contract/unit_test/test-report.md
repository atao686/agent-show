# Test Report

`cargo test --manifest-path src-tauri/Cargo.toml --test deep_discovery`

结果：3 passed。覆盖空 roots、默认排除、路径去重、并发上限、进度单调、取消终态和 SHA-256 前后一致。
