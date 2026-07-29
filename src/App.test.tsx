import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { App } from "./App";
import type { SnapshotClient } from "./snapshot/client";
import type {
  CapabilityMatrixDto,
  DeepDiscoveryProgressDto,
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

skills.assets.push({
  id: "skill:project-review",
  name: "project-review",
  description: "Project review",
  hasNameConflict: false,
  occurrences: [
    {
      id: 44,
      sourcePath: "D:\\Work\\Demo\\.agents\\skills\\project-review",
      scope: "project",
      projectRoot: "D:\\Work\\Demo\\",
      validity: "valid",
      validityDetail: "valid project fixture",
      agentIds: ["codex"],
    },
  ],
});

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

mcp.assets.push({
  id: "mcp:project-db",
  name: "project_db",
  transport: "stdio",
  command: "db.exe",
  environmentNames: [],
  headerNames: [],
  argumentCount: 0,
  redactedArgumentCount: 0,
  hasNameConflict: false,
  occurrences: [
    {
      id: 10,
      configPath: "D:\\Work\\Demo\\.codex\\config.toml",
      scope: "project",
      projectRoot: "d:/work/demo",
      validity: "valid",
      validityDetail: "valid project MCP fixture",
      agentIds: ["codex"],
    },
  ],
});

const matrix: CapabilityMatrixDto = {
  agents: snapshot.agents.map(({ id, name }) => ({ id, name })),
  rows: [
    {
      assetId: "skill:reviewer",
      assetName: "reviewer",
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
          occurrences: [{ id: 42, scope: "user" }],
          definitionSources: [],
        },
        {
          agentId: "kimi-cli",
          relation: "incompatible",
          occurrences: [],
          definitionSources: ["https://example.test/kimi"],
        },
        {
          agentId: "opencode",
          relation: "unknown",
          occurrences: [],
          definitionSources: [],
        },
      ],
    },
    {
      assetId: "mcp:compatible-only",
      assetName: "compatible_only",
      assetKind: "mcp",
      cells: snapshot.agents.map(({ id }) => ({
        agentId: id,
        relation: id === "codex" ? "compatible" : "unknown",
        occurrences: [],
        definitionSources:
          id === "codex" ? ["https://learn.chatgpt.com/docs/extend/mcp"] : [],
      })),
    },
  ],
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
    getCapabilityMatrix: async () => matrix,
    pickDeepDiscoveryRoots: async () => [],
    startDeepDiscovery: async () => "completed",
    cancelDeepDiscovery: async () => false,
    clearCache: async () => undefined,
    onDeepDiscoveryProgress: async () => () => undefined,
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

test("能力矩阵保留四种关系并支持二维键盘选择", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  render(<App client={makeClient()} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: /Capability Matrix/,
    }),
  );

  const list = await screen.findByRole("listbox", { name: "Capability matrix rows" });
  expect(within(list).getByText("Currently visible")).toBeVisible();
  expect(within(list).getAllByText("Theoretically compatible").length).toBeGreaterThan(0);
  expect(within(list).getByText("Explicitly incompatible")).toBeVisible();
  expect(within(list).getAllByText("Unknown").length).toBeGreaterThan(0);

  fireEvent.keyDown(list, { key: "ArrowRight" });
  expect(screen.getByRole("heading", { name: "reviewer" }).parentElement).toHaveTextContent("Codex");
  expect(screen.getByText("Discovered current visibility")).toBeVisible();
});

test("能力矩阵大 fixture 保持有界 DOM", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  const largeMatrix: CapabilityMatrixDto = {
    ...matrix,
    rows: Array.from({ length: 600 }, (_, index) => ({
      ...matrix.rows[0],
      assetId: `skill:matrix-${index}`,
      assetName: `matrix-${String(index).padStart(3, "0")}`,
    })),
  };
  render(<App client={makeClient({ getCapabilityMatrix: async () => largeMatrix })} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: /Capability Matrix/,
    }),
  );
  const list = await screen.findByRole("listbox", { name: "Capability matrix rows" });
  expect(within(list).getAllByRole("option").length).toBeLessThan(25);
  fireEvent.keyDown(list, { key: "End" });
  expect(screen.getByRole("heading", { name: "matrix-599" })).toBeVisible();
});

test("项目视图归一化 Windows 路径并分开直接与继承资产", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  render(<App client={makeClient()} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: /Projects/,
    }),
  );

  expect(await screen.findByRole("heading", { name: "D:\\Work\\Demo\\" })).toBeVisible();
  const direct = screen.getByRole("heading", { name: "Direct project assets" }).parentElement;
  const inherited = screen.getByRole("heading", { name: "Inherited user assets" }).parentElement;
  expect(direct).toHaveTextContent("project-review");
  expect(direct).toHaveTextContent("project_db");
  expect(inherited).toHaveTextContent("reviewer");
  expect(inherited).toHaveTextContent("node_repl");
  expect(inherited).toHaveTextContent("User scope");
});

test("Agent 详情把可见资产与理论兼容但不可见资产分开", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  render(<App client={makeClient()} />);
  fireEvent.click(await screen.findByRole("button", { name: /Codex/ }));

  const compatible = screen.getByRole("heading", {
    name: "Compatible but not currently visible",
  }).parentElement;
  expect(compatible).toHaveTextContent("compatible_only");
  expect(compatible).not.toHaveTextContent("reviewer");
  expect(compatible).toHaveTextContent("not runtime verified");
  expect(compatible).toHaveTextContent("Explicitly incompatible");
  expect(compatible).toHaveTextContent("Unknown");
});

test("深度发现无根时禁用启动并对 Windows 路径去重", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  const startDeepDiscovery = vi.fn(async () => "completed" as const);
  const getSnapshot = vi.fn(async () => snapshot);
  render(<App client={makeClient({ startDeepDiscovery, getSnapshot })} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );

  const start = screen.getByRole("button", { name: "Scan these roots" });
  expect(start).toBeDisabled();
  expect(screen.getByText(/Never scans a whole disk automatically/)).toBeVisible();

  const input = screen.getByRole("textbox", { name: "Directory path" });
  fireEvent.change(input, { target: { value: "D:/Work/Repo/" } });
  fireEvent.click(screen.getByRole("button", { name: "Add root" }));
  fireEvent.change(input, { target: { value: "d:\\work\\repo" } });
  fireEvent.click(screen.getByRole("button", { name: "Add root" }));
  const roots = screen.getByLabelText("Deep discovery roots");
  expect(within(roots).getAllByRole("article")).toHaveLength(1);

  fireEvent.click(start);
  await waitFor(() =>
    expect(startDeepDiscovery).toHaveBeenCalledWith(["D:\\Work\\Repo"]),
  );
  await waitFor(() => expect(getSnapshot).toHaveBeenCalledTimes(2));
  expect(screen.getByText(/new complete sanitized snapshot is loaded/)).toBeVisible();
});

test("native directory selection adds multiple deduplicated roots without starting a scan", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  const pickDeepDiscoveryRoots = vi.fn(async () => [
    "D:/Work/Repo/",
    "d:\\work\\repo",
    "E:\\portable-tools\\",
  ]);
  const startDeepDiscovery = vi.fn(async () => "completed" as const);
  render(
    <App
      client={makeClient({
        pickDeepDiscoveryRoots,
        startDeepDiscovery,
      })}
    />,
  );
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );

  fireEvent.click(screen.getByRole("button", { name: "Select folders" }));

  const roots = await screen.findByLabelText("Deep discovery roots");
  await waitFor(() =>
    expect(within(roots).getAllByRole("article")).toHaveLength(2),
  );
  expect(roots).toHaveTextContent("D:\\Work\\Repo");
  expect(roots).toHaveTextContent("E:\\portable-tools");
  expect(startDeepDiscovery).not.toHaveBeenCalled();
});

test("cancelling native directory selection leaves roots empty", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  const pickDeepDiscoveryRoots = vi.fn(async () => []);
  render(<App client={makeClient({ pickDeepDiscoveryRoots })} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );

  fireEvent.click(screen.getByRole("button", { name: "Select folders" }));

  await waitFor(() => expect(pickDeepDiscoveryRoots).toHaveBeenCalledTimes(1));
  expect(screen.getByText(/No roots added/)).toBeVisible();
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

test("directory picker disables scan controls while open and hides backend errors", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  let rejectPicker: ((reason?: unknown) => void) | undefined;
  const pickDeepDiscoveryRoots = vi.fn(
    () =>
      new Promise<string[]>((_resolve, reject) => {
        rejectPicker = reject;
      }),
  );
  render(<App client={makeClient({ pickDeepDiscoveryRoots })} />);
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );

  fireEvent.click(screen.getByRole("button", { name: "Select folders" }));

  expect(screen.getByRole("button", { name: "Selecting…" })).toBeDisabled();
  expect(screen.getByRole("textbox", { name: "Directory path" })).toBeDisabled();
  expect(screen.getByRole("button", { name: "Scan these roots" })).toBeDisabled();
  rejectPicker?.(new Error("raw native dialog detail"));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "folder picker could not be opened",
  );
  expect(document.body).not.toHaveTextContent("raw native dialog detail");
});

test("深度发现显示单调进度并可立即取消", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  let progressListener:
    | ((progress: DeepDiscoveryProgressDto) => void)
    | undefined;
  const cancelDeepDiscovery = vi.fn(async () => true);
  const startDeepDiscovery = vi.fn(
    () => new Promise<"completed" | "cancelled">(() => undefined),
  );
  render(
    <App
      client={makeClient({
        startDeepDiscovery,
        cancelDeepDiscovery,
        onDeepDiscoveryProgress: async (listener) => {
          progressListener = listener;
          return () => undefined;
        },
      })}
    />,
  );
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );
  await waitFor(() => expect(progressListener).toBeDefined());
  fireEvent.change(screen.getByRole("textbox", { name: "Directory path" }), {
    target: { value: "D:\\large-fixture" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Add root" }));
  fireEvent.click(screen.getByRole("button", { name: "Scan these roots" }));
  await waitFor(() => expect(startDeepDiscovery).toHaveBeenCalledTimes(1));

  act(() => {
    progressListener?.({
      roots: ["D:\\large-fixture"],
      processedCount: 120,
      candidateCount: 3,
      phase: "scanning",
      finished: false,
      cancelled: false,
    });
  });
  const progressPanel = screen
    .getByRole("heading", { name: "Scan progress" })
    .closest("section");
  expect(progressPanel).not.toBeNull();
  expect(within(progressPanel!).getByText("120")).toBeVisible();
  expect(within(progressPanel!).getByText("3")).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "Cancel now" }));
  expect(cancelDeepDiscovery).toHaveBeenCalledTimes(1);

  act(() => {
    progressListener?.({
      roots: ["D:\\large-fixture"],
      processedCount: 120,
      candidateCount: 3,
      phase: "cancelled",
      finished: true,
      cancelled: true,
    });
  });
  expect(screen.getByText(/last complete snapshot remains visible/)).toBeVisible();
});

test("深度发现失败时保留快照并显示安全错误", async () => {
  localStorage.setItem("agent-show.locale", "en-US");
  render(
    <App
      client={makeClient({
        startDeepDiscovery: async () => {
          throw new Error("raw backend detail");
        },
      })}
    />,
  );
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "Deep Discovery",
    }),
  );
  fireEvent.change(screen.getByRole("textbox", { name: "Directory path" }), {
    target: { value: "D:\\fixture" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Add root" }));
  fireEvent.click(screen.getByRole("button", { name: "Scan these roots" }));

  expect(await screen.findByRole("alert")).toHaveTextContent(
    "last complete snapshot remains visible",
  );
  expect(document.body).not.toHaveTextContent("raw backend detail");
});

test("清除本地缓存需要二次确认且成功后不自动扫描", async () => {
  const clearedSnapshot: ScanSnapshotDto = {
    scannedAt: "2026-07-29T12:00:00+08:00",
    source: "cached",
    durationMs: 0,
    agents: snapshot.agents.map((agent) => ({
      ...agent,
      presence: "not-found",
      installations: [],
      skillCount: 0,
      mcpCount: 0,
      warningCount: 0,
      evidence: [],
    })),
  };
  const getSnapshot = vi
    .fn<() => Promise<ScanSnapshotDto>>()
    .mockResolvedValueOnce(snapshot)
    .mockResolvedValue(clearedSnapshot);
  const clearCache = vi.fn(async () => undefined);
  const runQuickDiscovery = vi.fn(pending);
  render(
    <App
      client={makeClient({ getSnapshot, clearCache, runQuickDiscovery })}
    />,
  );

  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "设置",
    }),
  );
  fireEvent.click(screen.getByRole("button", { name: "清除本地缓存" }));
  expect(clearCache).not.toHaveBeenCalled();
  expect(screen.getByText(/直到下次重新扫描/)).toBeVisible();

  fireEvent.click(screen.getByRole("button", { name: "确认清除" }));
  await waitFor(() => expect(clearCache).toHaveBeenCalledTimes(1));
  expect(await screen.findByRole("status")).toHaveTextContent("未自动开始扫描");
  expect(getSnapshot).toHaveBeenCalledTimes(2);
  expect(runQuickDiscovery).toHaveBeenCalledTimes(1);

  fireEvent.click(
    within(screen.getByRole("navigation")).getByRole("button", {
      name: /概览/,
    }),
  );
  const agentGrid = screen.getByLabelText("本机 Agent");
  expect(within(agentGrid).getAllByText("未发现")).toHaveLength(4);
});

test("清除本地缓存失败时保留当前快照", async () => {
  render(
    <App
      client={makeClient({
        clearCache: async () => {
          throw new Error("controlled clear failure");
        },
      })}
    />,
  );
  fireEvent.click(
    within(await screen.findByRole("navigation")).getByRole("button", {
      name: "设置",
    }),
  );
  fireEvent.click(screen.getByRole("button", { name: "清除本地缓存" }));
  fireEvent.click(screen.getByRole("button", { name: "确认清除" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("现有快照保持不变");
  expect(screen.getByText(/缓存快照/)).toBeVisible();
});
