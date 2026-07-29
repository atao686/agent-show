# Delivery Summary

环境：Windows 10.0.26200 x64、WebView2 150.0.4078.105、MSVC 2022、
Rust 1.97.1、Node 24.18.0。

最终发布候选：

- executable：11,426,816 bytes，
  SHA-256 `402A8AE3BB6111B2A3F7A34DB62B418D8656BF62C5D0D16F723165CD62C4629C`
- NSIS：3,146,254 bytes，
  SHA-256 `7B40DBC0AAAF4F0CB4C33E86989B262E0FA1898715C4043AAAE2FCF191C64D7B`

packaged probe：

- process count 8；idle CPU 0%
- host working set 38.99 MiB
- process-tree working-set sum 391.21 MiB；private bytes 189.66 MiB
- remote TCP 0
- close requested true；10 秒内退出 true；exit code 0
- isolated APPDATA 在探针结束后自动清理

当前机器 Agent baseline 与 Spec 一致；LICENSE/NOTICE 位于 release resources。
安装器未执行、未签名、未发布。
