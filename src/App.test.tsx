import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { App } from "./App";
import type { SnapshotClient } from "./snapshot/client";
import type {
  McpInventoryDto,
  ScanSnapshotDto,
  SkillInventoryDto,
} from "./snapshot/types";

const snapshot: ScanSnapshotDto = {
  scannedAt: "2026-07-29T10:30:00+08:00",
  source: "cached",
  durationMs: 0,
  agents: [
    {
      id: "claude-code",
      name: "Claude Code",
      presence: "config-only",
      installations: [],
      skillCount: 1,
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
          version: "0.145.0",
        },
      ],
      skillCount: 1,
      mcpCount: 1,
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
      evidence: [],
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
};

const skills: SkillInventoryDto = {
  assets: [
    {
      id: "skill:reviewer",
      name: "reviewer",
      description: "Review changes",
      fingerprint: "abc",
      hasNameConflict: false,
      occurrences: [
        {
          id: 42,
          sourcePath: "C:\\skills\\reviewer",
          scope: "user",
          fingerprint: "abc",
          validity: "valid",
          validityDetail: "valid fixture",
          agentIds: ["codex"],
        },
      ],
    },
    {
      id: "skill:claude-only",
      name: "claude-only",
      description: "Claude only",
      fingerprint: "def",
      hasNameConflict: false,
      occurrences: [
        {
          id: 43,
          sourcePath: "C:\\skills\\claude",
          scope: "user",
          fingerprint: "def",
          validity: "warning",
          validityDetail: "warning fixture",
          agentIds: ["claude-code"],
        },
      ],
    },
  ],
};

const mcp: McpInventoryDto = {
  assets: [
    {
      id: "mcp:node",
      name: "node_repl",
      transport: "stdio",
      command: "node.exe",
      environmentNames: ["NODE_ENV"],
      headerNames: [],
      argumentCount: 2,
      redactedArgumentCount: 1,
      fingerprint: "safe-fingerprint",
      hasNameConflict: false,
      occurrences: [
        {
          id: 9,
          configPath: "C:\\Users\\Administrator\\.codex\\config.toml",
          scope: "user",
          validity: "valid",
          validityDetail: "MCP static fixture",
          agentIds: ["codex"],
        },
      ],
    },
  ],
  findings: [],
};

function pending(): Promise<void> {
  return new Promise(() => undefined);
}

function makeClient(overrides: Partial<SnapshotClient> = {}): SnapshotClient {
  return {
    getSnapshot: async () => snapshot,
    runQuickDiscovery: pending,
    getSkillInventory: async () => skills,
    getMcpInventory: async () => mcp,
    previewSkill: async (occurrenceId) => ({
      occurrenceId,
      name: "reviewer",
      sourcePath: "C:\\skills\\reviewer",
      fingerprint: "abc",
      content: "# SAFE_PREVIEW_BODY",
    }),
    ...overrides,
  };
}

test("缓存快照先于后台刷新显示四个 Agent", async () => {
  render(<App client={makeClient()} />);

  expect(await screen.findByRole("heading", { name: "你的 Agent，一眼看清。" })).toBeVisible();
  const agentGrid = screen.getByLabelText("本机 Agent");
  expect(within(agentGrid).getByRole("button", { name: /Claude Code/ })).toHaveTextContent("仅有配置");
  expect(within(agentGrid).getByRole("button", { name: /Codex/ })).toHaveTextContent("命令可用");
  expect(screen.getByText(/缓存快照/)).toBeVisible();
});

test("后台刷新失败时保留缓存并提供非阻断状态", async () => {
  const runQuickDiscovery = vi.fn(async () => {
    throw new Error("controlled failure");
  });
  render(<App client={makeClient({ runQuickDiscovery })} />);

  expect(await screen.findByRole("button", { name: /Codex/ })).toBeVisible();
  expect(await screen.findByRole("status")).toHaveTextContent("刷新失败");
  expect(screen.getByRole("button", { name: /Codex/ })).toBeVisible();
});

test("刷新成功后重新读取三类安全资源", async () => {
  const getSnapshot = vi.fn(async () => snapshot);
  const getSkillInventory = vi.fn(async () => skills);
  const getMcpInventory = vi.fn(async () => mcp);
  render(
    <App
      client={makeClient({
        getSnapshot,
        getSkillInventory,
        getMcpInventory,
        runQuickDiscovery: async () => undefined,
      })}
    />,
  );

  await waitFor(() => expect(getSnapshot).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(getSkillInventory).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(getMcpInventory).toHaveBeenCalledTimes(2));
  expect(screen.getByRole("button", { name: "重新扫描" })).toBeEnabled();
});

test("语言切换使用本地资源并保存偏好", async () => {
  render(<App client={makeClient()} />);
  await screen.findByRole("heading", { name: "你的 Agent，一眼看清。" });

  fireEvent.change(screen.getByRole("combobox", { name: "语言" }), {
    target: { value: "en-US" },
  });
  expect(await screen.findByRole("heading", { name: "Your Agents, at a glance." })).toBeVisible();
  expect(localStorage.getItem("agent-show.locale")).toBe("en-US");
  expect(document.documentElement.lang).toBe("en-US");
});

test("Attention 可导航到 config-only Agent 详情", async () => {
  render(<App client={makeClient()} />);
  const attention = await screen.findByRole("button", {
    name: /Agent 仅有配置.*Claude Code/,
  });
  fireEvent.click(attention);

  expect(screen.getByRole("heading", { name: "Claude Code" })).toBeVisible();
  expect(screen.getByText("没有发现运行时安装实例。")).toBeVisible();
});

test("Agent 详情只展示 occurrence 声明的当前可见资产", async () => {
  render(<App client={makeClient()} />);
  fireEvent.click(await screen.findByRole("button", { name: /Codex/ }));

  expect(screen.getByRole("heading", { name: "Codex" })).toBeVisible();
  expect(screen.getByText("reviewer")).toBeVisible();
  expect(screen.getByText("node_repl")).toBeVisible();
  expect(screen.queryByText("claude-only")).not.toBeInTheDocument();
  expect(screen.getByText(/不推断理论兼容性/)).toBeVisible();
});

test("Skill 大列表保持有界 DOM 并支持 End 键选择", async () => {
  const manySkills: SkillInventoryDto = {
    assets: Array.from({ length: 600 }, (_, index) => ({
      id: `skill:${index}`,
      name: `skill-${String(index).padStart(3, "0")}`,
      description: `description ${index}`,
      fingerprint: `fingerprint-${index}`,
      hasNameConflict: false,
      occurrences: [
        {
          id: index + 1,
          sourcePath: `C:\\skills\\${index}`,
          scope: "user" as const,
          fingerprint: `fingerprint-${index}`,
          validity: "valid" as const,
          validityDetail: "valid",
          agentIds: ["codex"],
        },
      ],
    })),
  };
  render(<App client={makeClient({ getSkillInventory: async () => manySkills })} />);
  fireEvent.click(within(await screen.findByRole("navigation")).getByRole("button", { name: /Skills/ }));
  const list = await screen.findByRole("listbox", { name: "Skill 资产列表" });

  expect(within(list).getAllByRole("option").length).toBeLessThan(25);
  fireEvent.keyDown(list, { key: "End" });
  expect(await screen.findByRole("heading", { name: "skill-599" })).toBeVisible();
});

test("Skill 预览只按 occurrence ID 加载", async () => {
  const previewSkill = vi.fn(makeClient().previewSkill);
  render(<App client={makeClient({ previewSkill })} />);
  fireEvent.click(within(await screen.findByRole("navigation")).getByRole("button", { name: /Skills/ }));
  fireEvent.click(await screen.findByRole("button", { name: "预览 SKILL.md" }));

  expect(await screen.findByText("# SAFE_PREVIEW_BODY")).toBeVisible();
  expect(previewSkill).toHaveBeenCalledWith(42);
});

test("MCP 页面只呈现脱敏字段并声明未连接或探测", async () => {
  const rawCanary = "AGENT_SHOW_UI_SECRET_CANARY";
  const unsafeFixture = {
    ...mcp,
    rawSecret: rawCanary,
  } as McpInventoryDto;
  render(<App client={makeClient({ getMcpInventory: async () => unsafeFixture })} />);
  fireEvent.click(await screen.findByRole("button", { name: /MCP Servers/ }));

  expect(await screen.findByRole("heading", { name: "node_repl" })).toBeVisible();
  expect(screen.getAllByText(/未连接、启动或探测/).length).toBeGreaterThan(0);
  expect(screen.getByText("NODE_ENV")).toBeVisible();
  expect(document.body).not.toHaveTextContent(rawCanary);
});
