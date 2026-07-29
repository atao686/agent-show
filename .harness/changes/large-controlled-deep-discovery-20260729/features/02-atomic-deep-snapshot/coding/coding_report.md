# Coding Report

新增 deep orchestration：遍历完成后重用现有 quick evidence、Skill/MCP 解析器，把项目 marker 转为 project roots，并只在所有阶段完成后调用 SQLite transaction。候选仅保存 agentId/path/detail，不读取或保存二进制正文。

修复历史：首次项目 marker 测试失败，原因是 marker 判断位于目录分支 `continue` 之后；已移到文件/目录共同分支前并重跑全部 focused tests。
