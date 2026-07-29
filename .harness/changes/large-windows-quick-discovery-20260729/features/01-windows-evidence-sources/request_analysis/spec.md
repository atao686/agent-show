# 功能 Spec：Windows 证据源

## 用户目标

打开 Agent Show 后，无需配置路径即可发现标准位置中的 Agent 运行时。

## 用户价值

同一个 Agent 的多个安装不会丢失，且用户能看出 shell 当前命中哪一个实例。

## 范围

- 从显式传入的 Windows 环境快照解析 PATH，production 使用当前进程环境。
- 按 Agent Definition 的 command candidates 检查每个 PATH 目录。
- 按出现顺序保留去重后的所有匹配；每个 Agent 只有首个匹配为当前 PATH 命中。
- 展开 `%USERPROFILE%`、`%APPDATA%` 等声明式配置路径，只记录存在类型和安全元数据。
- 对已发现命令附近的可信 `package.json` 读取包名/版本字段，不读取 Agent 配置正文。
- 不存在、重复、无权限和非 Unicode 路径不会使整个扫描失败。

## 不在范围

- SQLite 写入和 Tauri command。
- Skill/MCP 配置正文读取。
- 注册表、全盘或递归深度发现。
- 运行任何 Agent 命令。

## 假设

- 当前进程 PATH 与桌面应用要表达的用户命令环境一致。
- `.cmd`、`.exe` 和无扩展名候选均按普通文件证据处理，不执行或解析脚本正文。
- 无法可靠获得版本时返回未知，不降级为命令执行。

## 依赖

- 内置 `AgentDefinitionCatalog`。
- 现有 `DiscoveryEvidenceFixture` 证据模型（实施时重命名为 production 可复用类型）。

## 可观察验收标准

- AC1：受控 PATH 含两个 Codex 命令时，输出两个不同安装实例，且只有排序第一项标记当前命中。
- AC2：重复 PATH、候选名重复和大小写差异不会产生重复实例。
- AC3：存在标准配置目录但没有命令时，输出 `config-directory` 证据。
- AC4：不存在或无权限来源被安全跳过，其他 Agent 仍可完成发现。
- AC5：测试使用可执行拦截哨兵证明扫描路径没有启动 Agent 子进程。
- AC6：所有证据都带 Agent ID、kind、path 和非敏感 detail，可供后续状态追溯。

## 数据与边缘状态

- 空 PATH、缺失环境变量、无匹配项均返回空证据。
- 同一路径只保留一项；顺序以 PATH 和 definition candidate 顺序确定。
- 文件元数据读取失败不暴露正文且不阻断扫描。

## 验证方式

`cargo test --manifest-path src-tauri/Cargo.toml windows_discovery`

## 风险

Windows 大小写等价与 canonicalize 行为可能因路径存在性而不同，需使用稳定归一化键。
