# 编码报告

## 目标

提供绑定 occurrence 的按需预览，以及当前单页中的最小 Skill 资产入口。

## 改动文件

- `src-tauri/src/skills.rs`：canonical path、大小、fingerprint、UTF-8 检查。
- `src-tauri/src/lib.rs`、`desktop.rs`：preview/inventory DTO、repository 和 commands。
- `src-tauri/tests/skill_preview.rs`：unknown、outside、stale、超限、编码测试。
- `src/snapshot/*`、`src/App.tsx`、`src/styles.css`、`src/App.test.tsx`：最小入口。

## 实现说明

前端只能提交 occurrence ID。后端重新从 SQLite 获取已扫描路径，canonicalize
source/manifest，要求准确的直属 `SKILL.md`，然后重新校验 fingerprint。
正文只保留在当前 React state，并使用 `<pre>` 纯文本渲染。

## 范围纪律

未引入路由、Markdown 执行、筛选、虚拟列表或完整详情设计。

## 风险

文件正常编辑会触发 stale，需要刷新后再预览，这是有意的快照一致性行为。

## 验证

Rust preview tests、React tests、typecheck、frontend build 和 Clippy 通过。
