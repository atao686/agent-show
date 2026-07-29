# Coding Report

新增项目资产页。项目键只做字符串级 Windows 路径归一化；direct 来自匹配 projectRoot 的 project occurrence，inherited 来自对应 Agent 的 user occurrence，显示路径保留原值。

变更：`src/screens/ProjectBrowser.tsx`、`src/App.tsx`、`src/i18n.ts`、`src/styles.css`。
