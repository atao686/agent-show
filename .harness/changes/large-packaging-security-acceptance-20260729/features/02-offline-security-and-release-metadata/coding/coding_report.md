# Coding Report

将主窗口 capability 从 `core:default` 收紧为 `core:event:default`，只保留深度发现进度监听需要的 core event API。CSP 明确限制本地 script/style/image/font，connect 仅允许 Tauri IPC，并禁用 object/base/form。

新增 `NOTICE`，配置 `LICENSE`/`NOTICE` 为 bundle resources。新增零依赖 `scripts/release-audit.mjs`，检查 direct 网络/updater 依赖、tray/updater source token、Tauri plugin、capability、CSP、远程 UI 资源和许可证资源。

未替换依赖或引入第三方包。
