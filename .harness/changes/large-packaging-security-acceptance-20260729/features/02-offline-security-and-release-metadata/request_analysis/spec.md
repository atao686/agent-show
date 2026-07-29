# Spec

## 目标与价值

发布配置不引入网络、updater、tray 或后台驻留；许可证和本地资源边界可审计。

## 范围

- 审计 Cargo/npm direct dependencies、Tauri plugins/capabilities、CSP 和 UI 资源。
- 将 capability 从宽泛默认收紧到应用实际需要的 core event 权限。
- 添加 `NOTICE`，确保 `LICENSE`/`NOTICE` 进入 bundle。
- 自动化静态发行安全检查。

## Out of Scope

- 依赖替换、漏洞扫描服务、SBOM 签名、联网更新。

## 验收标准

1. direct dependencies 无网络 client/updater/tray plugin。
2. CSP 禁止远程 script/style/image/font/connect。
3. capability 仅允许深度进度事件所需权限。
4. bundle 配置包含 LICENSE/NOTICE 和本地 UI 资源。
5. 静态检查遇到 updater/remote asset/危险权限会失败。

## 验证

配置 schema/build、静态审计测试、grep 和 bundle 内容检查。

## 风险

权限收紧可能阻断 Tauri event listen；许可证资源路径配置错误。
