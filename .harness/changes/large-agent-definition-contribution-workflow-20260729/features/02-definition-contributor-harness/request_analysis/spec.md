# Definition Contributor Harness Spec

## 目标与价值

贡献者可通过一条稳定命令验证完整 Catalog，并从正反例 fixture 得到可操作且不泄密的
失败信息。

## 范围

- 增加 `validate-definitions` Rust CLI，可验证默认内置 Catalog 或显式文件。
- 增加 npm `definitions:check` 仓库入口。
- 增加最小有效、重复 ID、未知字段、危险路径等 fixtures。
- 集成测试验证 exit code、成功摘要和脱敏错误。

## Out of Scope

- 自动修改 Definition、生成 Definition、网络校验来源 URL、执行 Agent 命令。

## 假设与状态

- CLI 只读一个显式 JSON 文件，默认路径由仓库命令传入。
- 成功输出只包含 schema version 与 Agent 数量；失败输出不回显原始 JSON。
- 无效输入返回非零退出码，文件不可读与 Catalog 无效可区分但都不泄露正文。

## 验收标准

1. `npm run definitions:check` 验证内置 Catalog 并返回 0。
2. CLI 可接受显式 fixture 路径；有效 fixture 返回 0，无效 fixture 返回非零。
3. 未知字段、重复 ID、危险路径和无效命令均有稳定字段级错误。
4. CLI 不联网、不执行 Agent、不写入输入文件，也不打印输入正文。
5. fixtures 覆盖最小合法合同和至少四类拒绝路径。

## 验证

Rust CLI integration tests、fixture 哈希/元数据只读检查、npm command smoke。

## 风险

跨平台路径参数和 Cargo binary 测试环境可能不同；命令只依赖标准参数与显式路径。
