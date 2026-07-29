# 编码报告

## 目标

将 Skill occurrence 转换为可查询、可追溯且不保存正文的资产关系快照。

## 改动文件

- `src-tauri/src/lib.rs`：Skill schema、事务写入、身份/冲突、DTO/query、计数。
- `src-tauri/src/skills.rs`：稳定 scope/validity 存储值。
- `src-tauri/tests/skill_snapshot.rs`：身份、冲突、正文缺失测试。

## 实现说明

同 SHA-256 使用稳定 Logical Asset ID；物理 occurrence 按 scope/project/path
分离；多 Agent 通过 Visibility 连接。无指纹 occurrence 按物理来源保持独立。

## 范围纪律

正文从未传入 repository；未实现预览 command 或最终 Skill 页面。

## 风险

首版以内容完全相同作为可靠身份；上游来源身份留待未来扩展。

## 验证

4 个 focused tests、4 个既有 snapshot seam tests、format 和 Clippy 通过。
