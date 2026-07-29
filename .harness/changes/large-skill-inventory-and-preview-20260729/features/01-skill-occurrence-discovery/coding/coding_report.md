# 编码报告

## 目标

建立受限、只读且可测试的 Skill occurrence 发现基础。

## 改动文件

- `src-tauri/Cargo.toml`、`Cargo.lock`：增加已批准的 `sha2`。
- `src-tauri/src/lib.rs`：公开 `skills` 模块。
- `src-tauri/src/skills.rs`：scope、validity、occurrence、受限发现和指纹。
- `src-tauri/tests/skill_discovery.rs`：用户/项目、四态和链接越界 fixture。

## 实现说明

只枚举声明位置的直属子目录，不跟随符号链接；production 环境默认没有项目根。
正文最多读取 1 MiB，只用于 metadata/fingerprint，不进入 discovery DTO。

## 范围纪律

未修改 SQLite、Tauri command 或 React；这些保持在后续独立切片。

## 风险

frontmatter 使用保守的单行 `name`/`description` 解析，复杂 YAML 会得到 warning，
不会被错误标记为 invalid。

## 验证

focused integration/unit tests、format 和 Clippy 均通过。
