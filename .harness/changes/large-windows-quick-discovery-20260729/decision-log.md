# 决策日志

## 2026-07-29：只读发现不执行版本命令

**决策：** 版本只来自可信包记录或安全文件元数据；未知时保留为空。

**原因：** `--version` 仍会启动 Agent，可能触发首次初始化、更新或登录流程。

**影响：** 快速发现保持可审计只读，部分安装实例暂时不显示版本。

**Owner：** Agent Show maintainers

## 2026-07-29：分层实现 Windows 适配器

**决策：** 平台证据收集放在独立 Windows adapter，领域推导和 SQLite 保持平台无关。

**原因：** 符合 Windows-first 与未来平台隔离的既有 Spec。

**影响：** fixture 与 production source 使用同一证据契约。
