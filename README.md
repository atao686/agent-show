# Agent Show

Agent Show 是一个只读、离线的本机 Agent 资产浏览器。v1 面向 Windows，
用于发现 Claude Code、Codex、Kimi CLI、OpenCode 以及它们可见的 Skill 和
MCP Server；它不会修改配置、运行 Agent 或连接 MCP。

## 当前开发状态

- 产品 Spec、领域词汇、ADR 和 9 张实施工单已经完成；Agent Definition 贡献工作流
  已纳入仓库门禁。
- production React/TypeScript 首页已经建立，prototype 仍独立保留。
- Tauri 2 Windows 桌面壳、只读 command 边界和本地 SQLite 快照已经贯通。
- 声明式 Agent Definition Catalog 已包含 Claude Code、Codex、Kimi CLI、
  OpenCode。
- 真实 Windows 快速发现已经接入：PATH 多实例、标准配置证据、可信 npm
  包版本、五种 Agent Presence State、增量元数据缓存和扫描耗时都会进入
  SQLite 脱敏快照。
- 首页先显示缓存快照，再自动运行只读快速发现；失败时保留已有缓存。
- 用户可通过 Windows 原生多目录选择器或手工路径显式添加根目录，运行/取消有界深度发现，也可在设置页只清除
  Agent Show 自己的 SQLite 索引。
- 当前验收机基线为 Claude Code“仅有配置”、Codex/Kimi CLI“命令可用”、
  OpenCode“未发现”，最近 production smoke 完整链路为 79 ms/36 ms。

## 本地运行前端

```powershell
npm.cmd install
npm.cmd run dev
```

访问 `http://127.0.0.1:1420/`。浏览器开发模式使用明确标识的本机基线
fixture；Tauri 环境使用原生 command，不会回退到 fixture。

## 验证

```powershell
npm.cmd test
npm.cmd run check
npm.cmd run build
npm.cmd run tauri info
npm.cmd run definitions:check
npm.cmd run audit:release
```

Rust 后端与本机 production smoke：

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --test acceptance_machine -- --ignored --nocapture
```

production smoke 默认忽略，因为它断言当前 Windows 验收机的具体安装基线。

## Windows 离线安装包

```powershell
npm.cmd run bundle:windows
```

安装器输出到
`src-tauri/target/release/bundle/nsis/Agent Show_0.1.0_x64-setup.exe`。
它包含本地前端资源、`LICENSE` 和 `NOTICE`，没有 updater、tray 或后台服务。
当前安装器未签名，不应直接作为公开 Release 发布。

打包后的资源/网络/退出探针：

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/windows-package-probe.ps1
```

150 MiB idle 预算以宿主 `agent-show.exe` working set 判定；脚本同时输出完整
WebView2 进程树诊断值。WebView2 子进程属于 Edge 多进程模型，不能用
working-set 简单求和代替唯一物理内存。

构建桌面应用还需要：

- Rust stable（通过 rustup）
- Visual Studio 2022 Build Tools，包含“使用 C++ 的桌面开发”和 Windows SDK
- WebView2 Runtime

当前验收机器的开发工具已经安装为：

- Rust/Cargo：`D:\dev\rustup`、`D:\dev\cargo`
- Visual Studio 2022 Build Tools：`D:\dev\vs-build-tools`
- Windows SDK：`10.0.26100.0`

新终端会从用户环境变量读取 Rust 路径。

## 文档

- [产品规格](docs/product-spec.md)
- [原型结论](docs/prototype-verdict.md)
- [实施 Spec](.scratch/agent-show-v1/spec.md)
- [本地工单](.scratch/agent-show-v1/issues/)
- [Agent Definition 贡献指南](docs/agent-definitions.md)
- [参考实现策略](docs/reference-implementation-policy.md)
