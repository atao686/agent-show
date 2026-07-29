# 功能 Spec：Skill occurrence 发现

## 用户目标

无需手工填写标准用户目录即可看到四个内置 Agent 运行时能发现的 Skill；在
明确选择项目后，也能区分该项目中的 Skill。

## 用户价值

每个 Skill 发现实例都能追溯到 Agent Definition、真实位置和作用域，目录异常
不会阻断其他 Agent 的扫描。

## 范围

- 解析内置 Agent Definition 的 `skillLocations`。
- production 默认扫描用户作用域；测试和调用契约可显式传入零个或多个项目根目录。
- 每个 location 只枚举直属子目录，并以其中的 `SKILL.md` 作为 occurrence。
- 读取受大小限制的正文以计算 SHA-256，并提取保守的名称/描述元数据。
- 生成 Agent ID、source path、scope、project root、fingerprint 和 Static Validity。
- 单个不存在、无权限、非 UTF-8、超限或读取失败的文件不会中断全局扫描。

## 不在范围

- SQLite、Logical Asset 归并和 Name Conflict。
- Tauri 预览命令与前端。
- 项目选择/注册 UI、递归深度扫描、符号链接目录遍历。

## 假设

- `SKILL.md` 最大读取大小为 1 MiB；超限 occurrence 可追溯但判为 invalid。
- 仅直接子目录是标准 Skill 包边界，避免无界递归。
- 缺失可识别 frontmatter 时，目录名作为展示名称但 Static Validity 为 warning。
- production 不以 CWD 推断项目。

## 依赖

- 工单 01 的 Agent Definition Catalog。
- 工单 02 的 Windows 只读 discovery boundary。
- `sha2` 依赖已由用户随范围确认批准。

## 可观察验收标准

- AC1：用户级 fixture 中两个有效 `SKILL.md` 产生两个 user-scope occurrence，字段包含 Agent ID、来源路径和 SHA-256。
- AC2：未显式传项目根目录时，项目位置不会被扫描；传入后只在该根目录内解析 project-scope occurrence。
- AC3：同一物理 location 被多个 Agent Definition 引用时保留各自 Visibility 输入，不丢失来源 Agent。
- AC4：有效、warning、invalid、unknown 四种 Static Validity 都有确定性 fixture 覆盖。
- AC5：不存在、无权限、非 UTF-8、超限或读取失败来源不会阻断其他 occurrence。
- AC6：扫描不递归越出声明的 location，不执行 Agent、不联网、不写目标目录。

## 数据与边缘状态

- 空目录、缺失目录和零项目根目录均产生空结果。
- 路径采用稳定规范化键去重，但保留可展示来源。
- 文件在元数据读取和正文读取之间变化时返回 unknown，而非使用不一致摘要。

## 验证方式

`cargo test --manifest-path src-tauri/Cargo.toml skill_discovery`

## 风险

- Windows 非 Unicode 路径和 reparse point 需要避免 panic 或越界遍历。
- 简化 frontmatter 解析只能声明静态结构是否足够，不能保证 Agent 实际可用。
