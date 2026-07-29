# MCP 资产与后端脱敏主计划

## 需求

实施 `.scratch/agent-show-v1/issues/04-mcp-inventory-and-redaction.md`。

## 分类

- 需求分类：large
- 项目类型：backend（通过 Tauri DTO 暴露只读契约）
- 拆分策略：layered slices
- 理由：配置解析/脱敏必须先形成安全边界，随后才能安全地进行位置发现、身份归并、持久化与真机验收。
- 置信度：high

## 目标

只读发现 Claude Code、Codex、OpenCode 的 MCP Server 配置关系，并确保只有
Rust 后端生成的 Sanitized Summary 能进入 DTO、SQLite、缓存、错误和日志边界。

## 影响服务与仓库边界

- Agent Show desktop：根 Git 仓库内的 `src-tauri/` 后端、SQLite 和 Tauri 命令。
- `src/` 不实现完整 MCP 页面；工单 05 才拥有最终资产界面。

## 范围

- 解析 Agent Definition 声明的用户级配置和调用方显式提供项目根目录后的项目级配置。
- Claude JSON、Codex TOML、OpenCode 当前及兼容配置结构。
- 识别 `stdio`、HTTP/Streamable HTTP、SSE 和未知 transport。
- URL 删除 userinfo、query、fragment；环境变量/Header 只保留名称；参数值不进入公开摘要。
- 使用脱敏规范化摘要生成 Logical Asset 身份，并保存 occurrence、visibility、validity 和同名冲突。
- SQLite、Tauri DTO、缓存、错误和日志均不得包含原始配置或 secret canary。
- 新增已获用户明确授权的纯 Rust 依赖：`toml`、`url`、`json5`。

## 不在范围

- 完整 MCP 列表、详情和筛选界面。
- Capability Matrix、项目注册/切换、深度扫描。
- MCP 修改、启停、连接、探测、认证、登录或健康检查。
- Kimi MCP 位置猜测、Gemini CLI、远程组织配置、插件自带 MCP 解析。
- 原始配置预览、导出或持久化。

## 功能队列

| 顺序 | 功能 | 可用切片信号 | 状态 |
| --- | --- | --- | --- |
| 01 | mcp-parser-and-redaction | 受控配置可生成不含 canary 的 Sanitized Summary | delivered |
| 02 | mcp-occurrence-discovery | 用户级和显式项目级配置可产生可追溯 occurrence | delivered |
| 03 | mcp-identity-and-snapshot | 后端查询返回完整、脱敏的 MCP inventory | delivered |
| 04 | mcp-baseline-hardening | 真机只读扫描及全项目门禁通过 | delivered |

## 跨功能依赖

`02` 依赖 `01` 的安全解析边界；`03` 依赖 `02` 的 occurrence；`04` 对前三项
做整体安全、性能与回归验收。队列串行执行。

## 验证策略

- Rust fixture/table tests 覆盖三种配置方言、transport、失效配置和脱敏。
- 对序列化 DTO、SQLite 文件、缓存和错误文本执行 secret canary 字节扫描。
- 测试证明只读取显式位置、不使用 CWD，且不会 spawn、联网或写入扫描源。
- 运行 Cargo format、test、Clippy、build，前端 typecheck/test/build 和 Tauri build。
- ignored Windows acceptance smoke 只输出安全统计并校验 3 秒预算和只读元数据。

## 用户授权

2026-07-29：用户明确回复“确认落盘并继续实施工单04”，授权本计划落盘并在
范围、顺序和风险不变时连续实施，同时明确授权 `toml`、`url`、`json5` 三个依赖。
