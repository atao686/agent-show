# Deep Discovery Picker UI Spec

## 目标与价值

让用户无需准确记住 Windows 路径即可把一个或多个目录加入深度发现根列表，同时保留
手工输入和显式启动控制。

## 范围

- 扩展 `SnapshotClient` 与 dev fixture，暴露 `pickDeepDiscoveryRoots`。
- 深度发现页面增加原生目录选择按钮与选择中状态。
- 成功结果按现有 Windows root key 规则去重并追加。
- 取消为空操作；失败显示可访问错误；扫描和选择期间防止重复 command。
- 补齐中英文文案与响应式样式。

## Out of Scope

- 选择后自动扫描、历史保存、默认目录、移除手工输入、文件选择。

## 假设与状态

- picker 返回空数组表示用户取消，不视为错误。
- 返回多个目录时保留系统顺序，只追加未出现的 root。
- picker busy 时手工添加、再次选择和扫描按钮禁用；选择结束后恢复。
- 当前扫描运行时选择按钮禁用。

## 验收标准

1. 点击选择按钮调用一次 client command，并显示 busy/disabled 状态。
2. 多个选择结果加入 roots；大小写、斜杠或尾分隔符等价项只保留一个。
3. 取消不显示错误、不清空 roots、不启动扫描。
4. 失败显示 `role=alert`，现有 roots 和快照保持不变。
5. 手工输入、删除、显式启动和取消扫描行为无回归。
6. 键盘与可访问名称、中英文资源和窄屏布局可用。

## 验证

React interaction tests、typecheck、production build、浏览器可用时进行页面视觉/交互检查。

## 风险

测试环境不能显示 Windows 原生弹窗；前端通过 mock client 验证完整状态机，原生实际弹窗
由 Rust/Tauri/NSIS 和人工步骤补强。
