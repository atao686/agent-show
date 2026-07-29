import { fireEvent, render, screen, waitFor } from "@testing-library/react";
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
  getSkillInventory: async () => ({ assets: [] }),
  previewSkill: async (occurrenceId) => ({
    occurrenceId,
    name: "fixture",
    sourcePath: "C:\\fixture",
    fingerprint: "fixture",
    content: "fixture",
  }),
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

test("用户可从最小 Skill 入口按 occurrence 预览正文", async () => {
  const previewSkill = vi.fn(async (occurrenceId: number) => ({
    occurrenceId,
    name: "reviewer",
    sourcePath: "C:\\skills\\reviewer",
    fingerprint: "abc",
    content: "# SAFE_PREVIEW_BODY",
  }));
  const getSkillInventory = vi.fn(async () => ({
    assets: [
      {
        id: "skill:one",
        name: "reviewer",
        description: "Review changes",
        fingerprint: "abc",
        hasNameConflict: false,
        occurrences: [
          {
            id: 42,
            sourcePath: "C:\\skills\\reviewer",
            scope: "user" as const,
            fingerprint: "abc",
            validity: "valid" as const,
            validityDetail: "valid",
            agentIds: ["codex"],
          },
        ],
      },
    ],
  }));
  render(
    <App
      client={{ ...currentMachineBaseline, getSkillInventory, previewSkill }}
    />,
  );

  fireEvent.click(await screen.findByRole("button", { name: "Skills" }));
  expect(await screen.findByRole("heading", { name: "本机 Skills" })).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "预览 SKILL.md" }));
  expect(await screen.findByText("# SAFE_PREVIEW_BODY")).toBeVisible();
  expect(previewSkill).toHaveBeenCalledWith(42);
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
