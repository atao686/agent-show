import { render, screen, waitFor } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { App } from "./App";
import type { SnapshotClient } from "./snapshot/client";

const currentMachineBaseline: SnapshotClient = {
  getSnapshot: async () => ({
    scannedAt: "2026-07-29T10:30:00+08:00",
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
};

test("用户打开应用时可从缓存快照识别四个 Agent 的存在状态", async () => {
  render(<App client={currentMachineBaseline} />);

  expect(await screen.findByRole("heading", { name: "本机 Agent" })).toBeVisible();
  expect(screen.getByRole("button", { name: /Claude Code/ })).toHaveTextContent(
    "仅有配置",
  );
  expect(screen.getByRole("button", { name: /Codex/ })).toHaveTextContent(
    "命令可用",
  );
  expect(screen.getByRole("button", { name: /Kimi CLI/ })).toHaveTextContent(
    "命令可用",
  );
  expect(screen.getByRole("button", { name: /OpenCode/ })).toHaveTextContent(
    "未发现",
  );
  expect(screen.getByText("缓存快照 · 2026-07-29 10:30")).toBeVisible();
});

test("缓存首屏完成后自动运行快速发现", async () => {
  const runQuickDiscovery = vi.fn(async () => undefined);
  render(
    <App client={{ ...currentMachineBaseline, runQuickDiscovery }} />,
  );

  expect(await screen.findByRole("heading", { name: "本机 Agent" })).toBeVisible();
  await waitFor(() => expect(runQuickDiscovery).toHaveBeenCalledOnce());
});

test("后台快速发现失败时仍保留缓存快照", async () => {
  const runQuickDiscovery = vi.fn(async () => {
    throw new Error("controlled refresh failure");
  });
  render(<App client={{ ...currentMachineBaseline, runQuickDiscovery }} />);

  expect(await screen.findByRole("heading", { name: "本机 Agent" })).toBeVisible();
  await waitFor(() => expect(runQuickDiscovery).toHaveBeenCalledOnce());
  expect(screen.getByRole("button", { name: /Codex/ })).toHaveTextContent(
    "命令可用",
  );
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});
