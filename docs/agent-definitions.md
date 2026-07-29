# Agent Definition 贡献指南

Agent Definition 是项目维护的声明式识别知识。它随 Agent Show 一起审核、测试和发布；
产品用户不需要编写、导入或“注册” Definition。

## 权威文件

- Catalog：`src-tauri/definitions/agents.json`
- 结构合同：`src-tauri/definitions/agent-definition.schema.json`
- Rust 语义校验：`AgentDefinitionCatalog::from_json`，位于 `src-tauri/src/lib.rs`
- 最小合法 fixture：`src-tauri/tests/fixtures/definitions/valid-minimal.json`
- 合同与 CLI tests：`src-tauri/tests/definition_catalog.rs`、
  `src-tauri/tests/definition_contributor.rs`

JSON Schema 用于结构检查和编辑器提示；Rust 校验器是应用实际接受 Catalog 的权威边界。

## 字段合同

| 字段 | 要求 |
| --- | --- |
| `schemaVersion` | 当前只能是 `1` |
| `id` | 全局唯一的小写 kebab-case 稳定标识；发布后不要重命名 |
| `name` | 面向用户的非空名称 |
| `commandCandidates` | 至少一个纯文件名；不得包含目录、参数或 shell 片段 |
| `configEvidence` | 零个或多个用户级标准位置，只允许 `%USERPROFILE%`、`%APPDATA%`、`%LOCALAPPDATA%` 根 |
| `packageNames` | 可选的可信包记录名称，不得包含空白或控制字符 |
| `skillLocations` | 显式 `user` / `project` scope 与安全路径 |
| `mcpConfigLocations` | 显式 `user` / `project` scope 与安全路径 |
| `compatibility` | 只声明有权威资料支持的 Skill 格式与 MCP transport |
| `compatibility.sources` | 无凭据、无 query/fragment 的 HTTPS 权威资料 |

用户路径必须从允许的环境变量根开始；项目路径必须是相对路径。所有路径禁止绝对盘符、
UNC、`..`、通配符、控制字符和环境变量混用。Definition 不能包含脚本、命令参数、
解析代码、令牌、密码或其他秘密。

## 新增 Agent 的顺序

1. 收集官方资料，确认可执行文件名、标准配置位置、Skill 格式和 MCP transport。
   不要从“目录看起来相似”推断兼容性。
2. 在 `agents.json` 追加一份 Definition。不要修改现有 Agent 的稳定 ID。
3. 运行：

   ```powershell
   npm.cmd run definitions:check
   ```

4. 在 `src-tauri/tests/definition_catalog.rs` 更新内置身份期望，并为能力声明增加明确断言。
5. 参考 `valid-minimal.json` 添加或调整 fixture。至少覆盖：

   - PATH 或标准配置证据能产生预期 Presence State；
   - 用户/项目 Skill 与 MCP 位置只访问声明范围；
   - 不执行 Agent、不联网、不修改 fixture；
   - 新格式需要解析代码时，另开范围并提供脱敏、安全和错误隔离测试。

6. 运行完整门禁：

   ```powershell
   npm.cmd run definitions:check
   npm.cmd test
   npm.cmd run check
   npm.cmd run build
   npm.cmd run audit:release
   cargo fmt --manifest-path src-tauri/Cargo.toml --check
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
   cargo build --manifest-path src-tauri/Cargo.toml
   ```

## 评审清单

- 每个识别位置和兼容性结论都有可核对的权威来源。
- 没有秘密、原始配置、用户机器路径、脚本或 shell 参数。
- 没有联网探测、Agent/MCP 执行或扫描范围扩大。
- ID 唯一稳定；同一 Agent 的多个安装实例仍由发现模型处理，不复制 Definition。
- 所有新增路径都有明确 scope，且满足用户根或项目相对路径规则。
- 错误和测试输出不会回显可能的秘密值。
- Definition 验证、相关 discovery tests 和全量门禁全部通过。

## 明确不支持

V1 不支持终端用户自定义 Definition、动态导入、插件市场、在线 Catalog 或自动更新。
Gemini CLI 目前也不在内置范围。后续新增 Agent 仍由维护者或社区贡献者提交仓库变更，
经过审查后随新版本发布。
