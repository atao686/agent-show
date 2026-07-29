import type { SnapshotClient } from "./client";
import type { DeepDiscoveryProgressDto } from "./types";

const deepDiscoveryListeners = new Set<
  (progress: DeepDiscoveryProgressDto) => void
>();
let deepDiscoveryCancelled = false;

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
          {
            id: 2,
            sourcePath: "D:\\workspace\\demo\\.agents\\skills\\grilling",
            scope: "project",
            projectRoot: "D:\\workspace\\demo",
            fingerprint: "fixture-project-fingerprint",
            validity: "valid",
            validityDetail: "项目 SKILL.md 元数据可解析",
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
  getCapabilityMatrix: async () => ({
    agents: [
      { id: "claude-code", name: "Claude Code" },
      { id: "codex", name: "Codex" },
      { id: "kimi-cli", name: "Kimi CLI" },
      { id: "opencode", name: "OpenCode" },
    ],
    rows: [
      {
        assetId: "skill:fixture",
        assetName: "grilling",
        assetKind: "skill",
        cells: [
          {
            agentId: "claude-code",
            relation: "compatible",
            occurrences: [],
            definitionSources: ["https://code.claude.com/docs/en/slash-commands"],
          },
          {
            agentId: "codex",
            relation: "visible",
            occurrences: [
              { id: 1, scope: "user" },
              { id: 2, scope: "project", projectRoot: "D:\\workspace\\demo" },
            ],
            definitionSources: [],
          },
          {
            agentId: "kimi-cli",
            relation: "compatible",
            occurrences: [],
            definitionSources: ["https://www.kimi.com/code/docs/en/kimi-code-cli/customization/skills.html"],
          },
          {
            agentId: "opencode",
            relation: "compatible",
            occurrences: [],
            definitionSources: ["https://opencode.ai/docs/skills"],
          },
        ],
      },
    ],
  }),
  pickDeepDiscoveryRoots: async () => [],
  startDeepDiscovery: async (roots) => {
    deepDiscoveryCancelled = false;
    emitDeepProgress({
      roots,
      processedCount: 24,
      candidateCount: 1,
      phase: "scanning",
      finished: false,
      cancelled: false,
    });
    await Promise.resolve();
    const cancelled = deepDiscoveryCancelled;
    emitDeepProgress({
      roots,
      processedCount: 24,
      candidateCount: 1,
      phase: cancelled ? "cancelled" : "completed",
      finished: true,
      cancelled,
    });
    return cancelled ? "cancelled" : "completed";
  },
  cancelDeepDiscovery: async () => {
    deepDiscoveryCancelled = true;
    return true;
  },
  clearCache: async () => undefined,
  onDeepDiscoveryProgress: async (listener) => {
    deepDiscoveryListeners.add(listener);
    return () => deepDiscoveryListeners.delete(listener);
  },
  previewSkill: async (occurrenceId) => ({
    occurrenceId,
    name: "grilling",
    sourcePath: "C:\\Users\\Administrator\\.agents\\skills\\grilling",
    fingerprint: "fixture-fingerprint",
    content: "---\nname: grilling\ndescription: 用于审视想法\n---",
  }),
};

function emitDeepProgress(progress: DeepDiscoveryProgressDto) {
  for (const listener of deepDiscoveryListeners) listener(progress);
}
