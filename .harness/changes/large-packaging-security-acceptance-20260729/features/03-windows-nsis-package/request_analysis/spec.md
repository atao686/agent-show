# Spec

## 目标与价值

当前 Windows 构建机可从干净源码生成 Agent Show NSIS 安装器及 release executable。

## 范围

- 启用 Tauri bundle，目标仅 NSIS。
- 配置图标、许可证资源与合理安装器元数据。
- 构建 release executable 和 NSIS installer。
- 校验文件存在、非空、命名/版本和内嵌本地前端资源。

## Out of Scope

- 运行安装器、代码签名、自动上传、MSI。

## 验收标准

1. `npm.cmd run tauri build -- --bundles nsis` 成功。
2. release executable 和 `.exe` installer 存在且非空。
3. bundle 无外部 frontend URL/updater 配置，LICENSE/NOTICE 可随发行物获得。
4. 重复命令不依赖手工修改生成文件。

## 验证

Tauri NSIS build、artifact hash/size、release executable smoke。

## 风险

首次 NSIS 工具链下载或 Windows 文件锁；未签名安装器会触发系统信誉提示。
