import type { SnapshotClient } from "./client";

export const devFixtureClient: SnapshotClient = {
  getSnapshot: async () => ({
    scannedAt: new Date().toISOString(),
    source: "cached",
    durationMs: 0,
    agents: [
      {
        id: "claude-code",
        name: "Claude Code",
        presence: "config-only",
        installations: [],
        skillCount: 14,
        mcpCount: 0,
        warningCount: 1,
        evidence: [
          {
            kind: "config-directory",
            path: "C:\\Users\\Administrator\\.claude",
            detail: "发现用户配置目录",
          },
        ],
      },
      {
        id: "codex",
        name: "Codex",
        presence: "command-available",
        installations: [
          {
            path: "D:\\dev\\npm-global\\codex.cmd",
            selectedByPath: true,
          },
        ],
        skillCount: 4,
        mcpCount: 2,
        warningCount: 0,
        evidence: [
          {
            kind: "path-command",
            path: "D:\\dev\\npm-global\\codex.cmd",
            detail: "当前 PATH 命中",
          },
        ],
      },
      {
        id: "kimi-cli",
        name: "Kimi CLI",
        presence: "command-available",
        installations: [
          {
            path: "D:\\agent\\kimi-code\\bin\\kimi.exe",
            selectedByPath: true,
          },
        ],
        skillCount: 0,
        mcpCount: 0,
        warningCount: 0,
        evidence: [
          {
            kind: "path-command",
            path: "D:\\agent\\kimi-code\\bin\\kimi.exe",
            detail: "当前 PATH 命中",
          },
        ],
      },
      {
        id: "opencode",
        name: "OpenCode",
        presence: "not-found",
        installations: [],
        skillCount: 0,
        mcpCount: 0,
        warningCount: 0,
        evidence: [],
      },
    ],
  }),
  runQuickDiscovery: async () => undefined,
  getSkillInventory: async () => ({
    assets: [
      {
        id: "skill:fixture",
        name: "grilling",
        description: "用于审视和压力测试产品想法",
        fingerprint: "fixture-fingerprint",
        hasNameConflict: false,
        occurrences: [
          {
            id: 1,
            sourcePath: "C:\\Users\\Administrator\\.agents\\skills\\grilling",
            scope: "user",
            fingerprint: "fixture-fingerprint",
            validity: "valid",
            validityDetail: "SKILL.md 元数据可解析",
            agentIds: ["codex"],
          },
        ],
      },
    ],
  }),
  getMcpInventory: async () => ({
    assets: [
      {
        id: "mcp:fixture",
        name: "node_repl",
        transport: "stdio",
        command: "node",
        environmentNames: ["NODE_ENV"],
        headerNames: [],
        argumentCount: 1,
        redactedArgumentCount: 0,
        fingerprint: "fixture-mcp-fingerprint",
        hasNameConflict: false,
        occurrences: [
          {
            id: 10,
            configPath: "C:\\Users\\Administrator\\.codex\\config.toml",
            scope: "user",
            validity: "valid",
            validityDetail: "MCP 静态配置可解析",
            agentIds: ["codex"],
          },
        ],
      },
    ],
    findings: [],
  }),
  previewSkill: async (occurrenceId) => ({
    occurrenceId,
    name: "grilling",
    sourcePath: "C:\\Users\\Administrator\\.agents\\skills\\grilling",
    fingerprint: "fixture-fingerprint",
    content: "---\nname: grilling\ndescription: 用于审视想法\n---",
  }),
};
