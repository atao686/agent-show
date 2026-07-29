# 决策日志

## 2026-07-29：首个 Windows 发布物使用 NSIS

工单只要求 Windows 离线安装包。NSIS 是 Tauri 直接支持的单文件安装器；MSI、代码签名和公开发布留在 backlog。

## 2026-07-29：构建不等于发布或安装

本工单生成并检查安装包，但不运行安装器、不覆盖现有安装、不创建 GitHub Release。

## 2026-07-29：NOTICE 只记录项目自身声明

Apache-2.0 `LICENSE` 已存在；新增简短 `NOTICE` 并随 bundle 分发。第三方依赖许可证清单单独审计，不虚构第三方 NOTICE 内容。
