# Spec

## 目标与价值

发布候选在约定 Windows 机器上满足离线只读产品基线，并留下可重复验收证据。

## 范围

- production quick-discovery 基线与 3 秒预算。
- packaged executable 启动、idle CPU/working set、网络连接和关闭退出。
- 大 fixture/深度取消/哈希/secret regression。
- 全量 Rust/npm gates、artifact/license audit、README/issue/wiki/Harness 回写。

## Out of Scope

- 安装器交互、长期 soak、签名信誉、公开发布。

## 假设

- idle 采样在启动稳定后进行；150 MiB 预算以宿主 `agent-show.exe` working set 为
  pass/fail 指标。WebView2 使用 Edge 多进程模型，进程树 working-set 求和会重复计算
  共享页面，因此作为透明诊断值记录，不作为该预算判定值；同时记录进程树 private bytes。
- 网络验收检查应用进程拥有的 TCP 连接与静态能力，不声称捕获所有内核级流量。

## 验收标准

1. 当前机器四个 Agent presence 与 Spec 基线一致，quick scan 各阶段不超过 3 秒。
2. packaged executable 宿主进程 idle working set 约不超过 150 MiB，完整进程树诊断值
   被记录，采样 CPU 接近 0。
3. 关闭主窗口后进程在限定时间退出，无 tray/background service。
4. 应用进程没有远程 TCP 连接，核心离线流程和静态审计通过。
5. 全量测试/build/lint/typecheck、深度大 fixture、哈希与 secret regression 通过。
6. 发布物包含本地 UI 与许可证，文档状态一致。

## 验证

ignored acceptance smoke、PowerShell packaged-process probe、全量 gates、artifact audit。

## 风险

资源值受 WebView2/机器负载影响；浏览器或 GUI 自动化环境可能不可用。
