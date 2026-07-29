# Agent 资产管理

这个上下文描述本机 AI 编程 Agent 及其能力资产的发现、关系与只读审视。第一版聚焦资产展示，不承载或编排 Agent 的运行会话。

## Language

**Agent 资产浏览器（Agent Asset Explorer）**:
只读发现并展示本机 Agent 运行时、Skill、MCP 及其关联关系的本地界面；第一版回答“有什么、谁能看到什么、证据与配置是否有效”，不修改配置，也不负责运行 Agent 会话。
_Avoid_: Agent 资产控制台、Agent 管理器、Agent 运行控制台、会话管理器

**Agent 运行时（Agent Runtime）**:
一种拥有独立命令或配置位置的 AI 编程宿主程序，例如 Claude Code、Codex、Kimi CLI 或 OpenCode；一个 Agent 运行时在本机可以拥有多个安装实例。
_Avoid_: Agent、客户端、模型、机器人

**运行时安装实例（Runtime Installation）**:
一个 Agent 运行时在本机某个具体可执行位置或包安装记录中的一次实际出现；多个实例必须分别保留，并标明系统命令当前命中的实例。
_Avoid_: Agent 运行时、安装状态

**Agent 存在状态（Agent Presence State）**:
根据发现证据对 Agent 运行时在本机存在情况作出的分级描述：命令可用、发现安装、仅有配置、候选项或未发现；它不保证 Agent 能正常运行。
_Avoid_: 已安装、健康状态、可用性

**静态有效性（Static Validity）**:
仅根据本地文件和配置结构判断 Skill 或 MCP 配置是否可解析、字段是否完整；它不启动程序、不连接服务，也不保证能力实际可用。
_Avoid_: 健康、在线、可运行

**脱敏摘要（Sanitized Summary）**:
在原生后端移除秘密值后形成的 MCP 展示信息，只保留识别配置关系所需的非敏感元数据；原始秘密不得进入前端、日志或缓存。
_Avoid_: 原始配置、前端遮罩、完整配置

**扫描快照（Scan Snapshot）**:
仅保存在本机的脱敏资产索引，记录一次发现所得的非敏感元数据、关系和时间；它用于快速展示与增量刷新，不是配置备份。
_Avoid_: 配置副本、云同步、扫描历史

**Agent 配置角色（Agent Profile）**:
依附于某个 Agent 运行时的自定义角色或子 Agent，例如 reviewer 或 planner；它不是独立的 Agent 运行时，也不属于第一版管理范围。
_Avoid_: Agent、子程序、运行时

**发现证据（Discovery Evidence）**:
支持某个 Agent 运行时存在或曾经存在的可验证事实，例如可执行文件、安装记录或配置数据；证据本身不等同于“已安装”。
_Avoid_: 安装状态、扫描结果

**快速发现（Quick Discovery）**:
默认执行的有限范围发现过程，检查高置信度的标准来源，以较低成本识别大多数 Agent 运行时。
_Avoid_: 全盘扫描

**深度发现（Deep Discovery）**:
由用户主动发起、在用户选定位置内查找非标准或便携式 Agent 运行时的只读发现过程。
_Avoid_: 自动全盘扫描、后台扫描

**Agent 定义（Agent Definition）**:
由产品维护者提供的声明式知识，描述一种 Agent 运行时的识别证据、资产位置和能力格式；它不包含可执行代码，也不需要产品用户编写。
_Avoid_: 用户配置、Agent 注册、扫描脚本

**Agent 定义目录（Agent Definition Catalog）**:
随应用自动加载的一组 Agent 定义。第一版随应用发布和更新，不要求用户注册 Agent 或维护定义。
_Avoid_: Agent 注册表、插件市场、用户 Agent 列表

**Skill**:
由一个或多个 Agent 运行时识别的、自包含的可复用指令或能力包，通常以 `SKILL.md` 描述自身。
_Avoid_: Prompt、Command、Hook、Plugin、Rule

**MCP Server**:
通过 Model Context Protocol 向 Agent 运行时提供工具、资源或提示的外部能力服务；资产浏览器只读取其配置关系，不启动或调用该服务。
_Avoid_: Tool、Plugin、API

**逻辑资产（Logical Asset）**:
代表一个独立 Skill 或 MCP Server 的身份；只有来源或内容指纹等可靠证据一致时，多个发现实例才归属于同一逻辑资产。
_Avoid_: 文件夹、配置项、同名资产

**发现实例（Asset Occurrence）**:
某个逻辑资产在本机具体位置或配置中的一次实际出现；同一逻辑资产可以拥有多个发现实例。
_Avoid_: 逻辑资产、安装

**可见关系（Visibility）**:
一个 Agent 运行时在特定作用域内能够看到某个发现实例的事实关系；它描述当前配置事实，不表示理论兼容性。
_Avoid_: 支持、兼容、拥有

**兼容性（Compatibility）**:
Agent 定义所声明的某个 Agent 运行时对一种 Skill 格式或 MCP transport 的理论支持程度；它与本机是否存在可见关系无关，也不表示经过运行验证。
_Avoid_: 当前可见、已配置、可用

**用户作用域（User Scope）**:
不依赖某个具体项目、对相应 Agent 运行时全局可见的资产作用域。
_Avoid_: 系统作用域、公共资产

**项目作用域（Project Scope）**:
仅在一个具体项目中对相应 Agent 运行时可见的资产作用域。
_Avoid_: 本地作用域、私有资产

**同名冲突（Name Conflict）**:
名称相同但缺少可靠同一性证据，或内容指纹不同的多个逻辑资产；资产浏览器必须分别展示，不能静默合并。
_Avoid_: 重复项
