# Feature Summary

## 状态

delivered

## 目标

建立 MCP 配置的强制脱敏解析边界。

## 范围

三种配置方言、transport、validity、安全摘要和指纹材料。

## 不在范围

位置发现、SQLite、Tauri DTO。

## 当前阶段

实现、测试和 review 完成。

## 验证证据

4 个 parser/redaction unit tests 通过；全量门禁通过。

## 风险

残余风险为未来配置方言漂移；未知类型会降级为安全 warning。

## 下一步

已交付。
