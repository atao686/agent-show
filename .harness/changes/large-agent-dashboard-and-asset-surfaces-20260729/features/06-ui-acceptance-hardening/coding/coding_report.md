# Coding Report

本次交付以 Prototype A 的信息层级重写 `src/` 生产界面，没有复制原型代码，也没有新增
npm/Rust 依赖。实现包括共享桌面壳、缓存优先刷新状态、Dashboard/Attention、Agent
详情、Skill/MCP 独立浏览器、固定行虚拟列表、本地双语资源和全部页面状态。

主要文件：`src/App.tsx`、`src/inventory/useInventory.ts`、`src/screens/`、
`src/components/VirtualList.tsx`、`src/i18n.ts`、`src/styles.css`。

边界保持只读：前端只调用现有 Tauri DTO/命令；MCP 只展示脱敏摘要；localStorage
只保存 locale；Capability Matrix、项目、深度扫描、修改、连接和发布均未实现。
