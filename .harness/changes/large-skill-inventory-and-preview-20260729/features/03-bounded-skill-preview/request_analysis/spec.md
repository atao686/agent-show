# 功能 Spec：受限 Skill 预览

## 用户目标

从已发现 Skill 打开 `SKILL.md` 正文，确认它是什么，而无需离开应用找目录。

## 用户价值

预览保持只读、按需且绑定已选择 occurrence，不会把任意文件读取能力暴露给前端。

## 范围

- Tauri command 只接受 occurrence ID，不接受任意路径。
- 后端从 SQLite 查找 occurrence，重新规范化 location 与 `SKILL.md`，校验文件仍在所选边界。
- 重新检查文件大小、可读性和当前 SHA-256；文件变化返回明确 stale 错误。
- 返回受大小限制的 UTF-8 正文和非敏感元数据，不保存正文、不记录正文日志。
- 前端增加最小 Skill inventory/preview 入口及 loading、empty、error、stale 状态。

## 不在范围

- 工单 05 的最终 Skill 列表、筛选、详情布局和虚拟化。
- Markdown 富文本执行、外链加载、文件编辑。

## 假设

- 最小入口可以复用当前单页结构，不引入完整路由系统。
- 正文按纯文本展示，避免执行嵌入 HTML。

## 依赖

- `02-skill-identity-and-snapshot`。

## 可观察验收标准

- AC1：有效 occurrence ID 返回对应 `SKILL.md` 正文及 fingerprint。
- AC2：未知 occurrence ID、路径越界、重解析后越界、超限、非 UTF-8 和不可读文件返回脱敏错误。
- AC3：扫描后文件内容变化导致 stale 错误，不把新正文冒充已扫描 occurrence。
- AC4：前端不能向 command 传任意文件路径。
- AC5：正文不进入 SQLite、inventory DTO、日志或前端持久缓存。
- AC6：用户能从最小 Skill 入口查看 loading、empty、成功和错误状态，正文以纯文本呈现。

## 验证方式

Rust command/service tests、路径攻击测试、React/Vitest 交互测试和生产构建。

## 风险

- Windows junction/reparse point 需要使用最终 canonical path 做边界判断。
- 扫描后正常编辑 Skill 会触发 stale，用户需刷新快照后再预览。
