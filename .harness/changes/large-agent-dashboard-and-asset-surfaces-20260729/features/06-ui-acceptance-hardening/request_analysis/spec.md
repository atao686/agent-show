# UI 验收加固 Spec

## 目标与价值

证明完整生产 UI 在可访问性、缓存首屏、大列表、离线资源和桌面构建下可验收。

## 范围

- 跨页面焦点/键盘/状态保留、双语完整性和窗口宽度检查。
- 0.5 秒缓存目标、虚拟列表 DOM 上限。
- HTML/CSS/build output 无 remote font/icon/CDN/network URL。
- 浏览器 production flow smoke 与截图。
- 全部 React/Rust/Tauri 质量门禁和 wiki/Harness 写回。

## 不在范围

- 补做前五项缺失基本状态、发布/部署。

## 验收标准

- AC1：缓存 Agent 内容在 controlled 0.5 秒预算内可见。
- AC2：导航、列表和详情关键流程仅键盘可完成，焦点可见。
- AC3：zh-CN/en-US 关键页面无缺失 key 或未本地化状态值。
- AC4：500+ 列表 DOM 有界且浏览器滚动/选择正确。
- AC5：源码和构建产物不引用远程资源；前端无文件系统/SQLite/config API。
- AC6：Vitest/typecheck/build、Cargo test/Clippy/format/build、Tauri build 和浏览器 smoke 通过。

## 验证

自动化 tests、静态 `rg`、本地浏览器截图/交互、完整质量门禁。

## 风险

浏览器与 Tauri WebView 差异；Tauri build 作为桌面集成补充。
