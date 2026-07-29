# MCP 配置实例发现 Spec

## 目标

依据 Agent Definition 只读发现用户级与显式项目级 MCP 配置实例，并保留来源、scope、project root 和 Agent 可见关系。

## 用户价值

用户能知道一个 MCP 声明来自哪个安全配置位置、对哪个 Agent 和作用域可见。

## 范围

- 解析 `mcpConfigLocations` 并展开用户环境变量。
- 项目位置仅针对调用方显式传入的 project roots。
- Claude `.claude.json` 顶层配置；其 `projects.<root>.mcpServers` 只匹配显式传入的对应 root。
- 按文件元数据复用仅含 Sanitized Summary 的缓存。
- 一个配置源失败不阻塞其他来源。

## 不在范围

- CWD 隐式项目、全盘扫描、非声明位置、执行/连接/探测、SQLite 资产归并。

## 假设

- Kimi Definition 没有 MCP 位置，因此结果为空且不猜测。
- 配置文件符号链接/重解析目标不跟随，以降低越界读取风险。

## 依赖

- Feature 01 的安全解析契约；工单 01 的 Agent Definition Catalog。

## 数据与状态

- occurrence 包含 agent ID、配置源路径、scope、project root、server 名称和 Sanitized Summary。
- 无法读取/解析的配置源产生安全 finding；不存在的声明位置静默跳过。

## 验收标准

- AC1：用户级 fixtures 从声明路径产生准确 occurrence 和 agent visibility。
- AC2：只有显式 project roots 会产生项目级 occurrence；改变进程 CWD 不改变结果。
- AC3：Claude 嵌套 project 配置只在路径与显式 root 匹配时出现。
- AC4：Kimi 不产生猜测位置；重复位置/项稳定去重。
- AC5：缓存只保存安全摘要，修改元数据后重解析，未修改文件可复用。
- AC6：扫描不修改源文件，不启动进程、不联网；单源失败不终止扫描。

## 验证

- 临时目录 location/scope/no-CWD/metadata tests。
- 只读文件签名前后比较与 process/network 静态边界检查。

## 风险

- Claude 用户文件混合全局和项目条目；按显式 root 严格匹配。
