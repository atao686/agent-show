# Skill 资产与预览

## 发现边界

用户作用域位置来自内置 Agent Definition，并在快速发现中自动扫描。项目作用域
位置只在调用方显式提供项目根目录后解析；桌面进程 CWD 永远不被默认为用户项目。
每个位置只枚举直属 Skill 目录，不递归全盘，也不跟随 Skill 目录或 manifest
符号链接。

## 身份与关系

- `SKILL.md` 在 1 MiB 上限内计算 SHA-256。
- 同一指纹的 occurrence 可以归属同一 Logical Asset。
- 名称不参与身份合并；同名异指纹或无可靠指纹会形成 Name Conflict。
- Asset Occurrence 保留来源路径、scope、project root、fingerprint 和 Static Validity。
- Visibility 单独连接 Agent Runtime 与 occurrence。

## 快照与增量

SQLite 保存逻辑资产、发现实例、可见关系、冲突、有效性和 fingerprint cache，
不保存完整 Skill 正文。未变化 manifest 以 path、size 和 mtime 复用指纹；
变化后重新读取和计算。

## 预览安全

前端只提交 occurrence ID。Rust 后端从 SQLite 重新取得路径，canonicalize
source 与 manifest，并要求目标准确位于所选 occurrence 下且文件名为
`SKILL.md`。正文重新检查 1 MiB、UTF-8 和扫描 fingerprint；变化时返回 stale，
不把新内容冒充旧快照。正文不进入数据库、inventory DTO、日志或持久缓存。

## 验收机基线（2026-07-29）

- Logical Assets：16
- Asset Occurrences：17
- Conflicted Assets：0
- 首次 production scan：57 ms
- 第二次 incremental scan：31 ms
- 第二次记录的 discovery duration：25 ms

该基线只描述当前 Windows 验收机，不是跨机器固定数量。
