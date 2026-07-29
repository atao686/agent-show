# Unit Test Report

- 文件：`src/App.test.tsx`、`src/test/setup.ts`
- 命令：`npm.cmd test -- --run --reporter=dot`
- 结果：9 passed，0 failed
- 覆盖：缓存首屏、刷新成功/失败、locale 持久化、Attention 导航、Agent 可见关系、
  600 项虚拟列表与键盘 End、Skill occurrence 预览、MCP 脱敏 canary。
- Rust 回归：29 个非忽略测试通过；1 个 acceptance-machine smoke 按设计忽略。
