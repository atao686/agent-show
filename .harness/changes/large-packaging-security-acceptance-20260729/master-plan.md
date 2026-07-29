# 打包、安全与最终验收主计划

## 来源与分类

- 来源：`.scratch/agent-show-v1/issues/08-packaging-security-and-acceptance.md`
- 分类：large / full-stack Windows desktop
- 策略：layered slices
- 状态：delivered
- 授权：2026-07-29 用户明确“继续，连续执行”，授权按工单顺序落盘并实施完整队列。

## 目标

交付可在当前 Windows 机器验证的离线 NSIS 安装包，补齐自身缓存清理、迁移、安全、许可证、性能和发布物证据。

## 范围

- Agent Show 自身缓存清理和 SQLite migration regression。
- 无网络/updater/tray/background service 审计与最小 Tauri 权限。
- Apache-2.0 LICENSE、适用 NOTICE、本地 bundle 资源。
- Windows NSIS bundle 和当前机器验收。

## Out of Scope

- 代码签名、GitHub Release、自动安装、MSI、多平台发布。
- Agent/MCP 执行或配置修改。

## 功能队列

| 顺序 | Feature | 可用切片 | 状态 |
| --- | --- | --- | --- |
| 01 | cache-lifecycle-and-migrations | 用户可只清理本应用快照，旧 schema 可升级 | delivered |
| 02 | offline-security-and-release-metadata | 可审计的离线权限与许可证边界 | delivered |
| 03 | windows-nsis-package | 可复现的 Windows NSIS 安装包 | delivered |
| 04 | acceptance-machine-and-delivery | 当前机器性能、安全和发布物验收证据 | delivered |

## 验证

Rust/React 测试、migration/cache regression、fmt、Clippy、typecheck、双端 build、NSIS bundle、当前机器 smoke、进程/资源/网络/产物审计。
