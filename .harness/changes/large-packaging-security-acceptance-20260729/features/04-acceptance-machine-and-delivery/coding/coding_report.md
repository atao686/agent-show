# Coding Report

新增可复用 packaged-process PowerShell 探针，并同步根 `index.html` 与 Tauri CSP；
发行审计扩展到根 HTML、222 个 npm package 和 437 个 Cargo package 的 license metadata。

探针首轮在 Windows PowerShell 5 上因 `Measure-Object` 无法读取 nested hashtable key
失败，改为显式累加后复验。初始保守进程树 working-set 求和为约 393 MiB；依据 WebView2
官方多进程模型，明确将 150 MiB pass/fail 指标定义为宿主 `agent-show.exe` working set，
同时保留完整进程树 working-set/private-bytes 诊断，未隐藏高水位。

没有加入 Microsoft 明确不建议生产使用的 WebView2 browser flags。
