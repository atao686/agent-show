# Coding Report

新增 `src-tauri/src/deep.rs`：显式根去重、默认排除、64 目录批次、最多 4 worker、不跟随 symlink/reparse point、Definition command filename 候选和协作式取消。实现只读取目录项元数据，不读取或写入候选文件。

变更保持在遍历核心和测试；未触及持久化、Tauri 或 UI。风险：系统排除采用名称匹配，用户显式选择同名业务目录也会跳过，符合默认保守策略。
