# MCP 资产与后端脱敏变更摘要

## 总体状态

delivered

## 当前功能

None

## 功能状态

| 功能 | 状态 | 验证 | 备注 |
| --- | --- | --- | --- |
| 01-mcp-parser-and-redaction | delivered | 4 unit tests | 安全解析边界 |
| 02-mcp-occurrence-discovery | delivered | 3 integration tests | 位置与作用域 |
| 03-mcp-identity-and-snapshot | delivered | 3 snapshot + 4 seam tests | 身份、SQLite、DTO |
| 04-mcp-baseline-hardening | delivered | 真机 smoke + 完整门禁 | 真机与完整门禁 |

## 授权

用户已确认范围、计划落盘、连续实施以及 `toml`、`url`、`json5` 依赖。

## 决策

- 项目配置只扫描显式提供的项目根目录，不使用 CWD。
- 参数原值不进入公开摘要；环境变量/Header 只暴露名称。
- 身份只使用脱敏后的规范化材料。
- 工单 04 不实现完整 MCP 页面。

## 下一步

提交并推送特性分支；不合并 main、不部署。

## 最终验收

- Windows：2 MCP Logical Assets、2 occurrences、0 conflict、0 finding。
- 性能：首次 103 ms、增量 43 ms、记录 duration 36 ms。
- Rust：29 passed、1 ignored（ignored smoke 已单独通过）。
- React：4 passed；TypeScript、frontend build、Clippy、format、Cargo/Tauri build 通过。
