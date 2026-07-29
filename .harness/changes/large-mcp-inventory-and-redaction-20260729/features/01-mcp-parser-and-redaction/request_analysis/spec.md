# MCP 配置解析与强制脱敏 Spec

## 目标

把受支持的 MCP 配置解析成可安全序列化的 Sanitized Summary，使原始秘密不会跨出 Rust 解析层。

## 用户价值

用户能确认本机声明了哪些 MCP 及其安全摘要，而不把令牌、密码或完整命令参数暴露给 UI/SQLite。

## 范围

- Claude JSON、Codex TOML、OpenCode JSON/JSONC 的内存解析。
- `stdio`、HTTP/Streamable HTTP、SSE、unknown transport。
- URL、环境变量、Header、参数的强制脱敏。
- `valid`、`warning`、`invalid`、`unknown` 静态状态和安全诊断。
- 单文件 1 MiB 上限；解析结果可生成安全规范化指纹材料。

## 不在范围

- 文件位置发现、SQLite、Tauri command、MCP 执行或网络访问。

## 假设

- 同一个配置源可能包含多个 MCP Server；单项异常不应污染其他项。
- DTO 不需要显示原始参数值；只需参数计数和脱敏计数。
- Header/环境变量值无论是否看似安全都不公开。

## 依赖

- `serde_json`、已授权的 `toml`、`url`、`json5`、现有 `sha2`。

## 数据与状态

- 摘要包含名称、transport、安全命令标识或安全 URL、环境变量名、Header 名、参数计数、有效性与安全说明。
- 错误消息只能包含安全位置/类型信息，不包含配置原文。

## 验收标准

- AC1：三种 Agent 的有效 fixture 均产生预期数量和 transport 的摘要。
- AC2：URL 的 userinfo、query、fragment 不出现在摘要或规范化身份材料。
- AC3：环境变量/Header 值和所有参数原值不出现在序列化摘要、错误文本或 debug 输出。
- AC4：secret canary 对所有可观察输出做字节搜索时不存在。
- AC5：超限、无法解析、未知 transport 产生可观察的安全 validity/diagnostic，不 panic。
- AC6：解析路径不启动进程、不访问网络、不写配置文件。

## 验证

- Rust table tests 与 canary serialization/error/debug 扫描。
- `cargo test`、`cargo fmt --check`、`cargo clippy -- -D warnings`。

## 风险

- 方言漂移和 secret-like 参数漏判；通过“参数值一律不公开”缩小泄漏面。
- 指纹材料过度脱敏导致误归并；保留安全命令标识、URL origin/path 和参数结构计数。
