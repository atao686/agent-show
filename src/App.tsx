import { useState } from "react";
import { useLocale } from "./i18n";
import { useInventory } from "./inventory/useInventory";
import { AgentDetail } from "./screens/AgentDetail";
import { CapabilityMatrix } from "./screens/CapabilityMatrix";
import { Dashboard, type AttentionTarget } from "./screens/Dashboard";
import { DeepDiscovery } from "./screens/DeepDiscovery";
import { McpBrowser } from "./screens/McpBrowser";
import { ProjectBrowser } from "./screens/ProjectBrowser";
import { Settings } from "./screens/Settings";
import { SkillBrowser } from "./screens/SkillBrowser";
import type { SnapshotClient } from "./snapshot/client";
import type { AgentRuntimeDto } from "./snapshot/types";
import "./styles.css";

type View =
  | "overview"
  | "agent"
  | "skills"
  | "mcp"
  | "matrix"
  | "projects"
  | "deep-discovery"
  | "settings";

export function App({ client }: { client: SnapshotClient }) {
  const { locale, setLocale, t } = useLocale();
  const inventory = useInventory(client);
  const [view, setView] = useState<View>("overview");
  const [agentId, setAgentId] = useState<string>();
  const [skillId, setSkillId] = useState<string>();
  const [mcpId, setMcpId] = useState<string>();
  const snapshot = inventory.snapshot.data;

  if (inventory.snapshot.loading && !snapshot) {
    return <main className="center-state"><p>{t("snapshotLoading")}</p></main>;
  }
  if (inventory.snapshot.error && !snapshot) {
    return <main className="center-state"><p role="alert">{t("snapshotLoadFailed")}</p></main>;
  }
  if (!snapshot) return null;

  const selectedAgent =
    snapshot.agents.find((agent) => agent.id === agentId) ?? snapshot.agents[0];

  function openAgent(agent: AgentRuntimeDto) {
    setAgentId(agent.id);
    setView("agent");
  }

  function openAttention(target: AttentionTarget) {
    if (target.view === "agent") {
      setAgentId(target.id);
      setView("agent");
    } else if (target.view === "skills") {
      if (target.id) setSkillId(target.id);
      setView("skills");
    } else {
      if (target.id) setMcpId(target.id);
      setView("mcp");
    }
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <button className="brand" type="button" onClick={() => setView("overview")}>
          <span className="brand__mark" aria-hidden="true">AS</span>
          <span>
            <strong>Agent Show</strong>
            <small>{t("appSubtitle")}</small>
          </span>
        </button>
        <nav aria-label={t("overview")}>
          <NavButton
            active={view === "overview"}
            label={t("overview")}
            count={snapshot.agents.length}
            onClick={() => setView("overview")}
          />
          <NavButton
            active={view === "agent"}
            label={t("agents")}
            count={snapshot.agents.length}
            onClick={() => {
              if (!agentId) setAgentId(snapshot.agents[0]?.id);
              setView("agent");
            }}
          />
          <NavButton
            active={view === "skills"}
            label={t("skills")}
            count={inventory.skills.data?.assets.length}
            onClick={() => setView("skills")}
          />
          <NavButton
            active={view === "mcp"}
            label={t("mcp")}
            count={inventory.mcp.data?.assets.length}
            onClick={() => setView("mcp")}
          />
          <NavButton
            active={view === "matrix"}
            label={t("matrix")}
            count={inventory.matrix.data?.rows.length}
            onClick={() => setView("matrix")}
          />
          <NavButton
            active={view === "projects"}
            label={t("projects")}
            onClick={() => setView("projects")}
          />
          <NavButton
            active={view === "deep-discovery"}
            label={t("deepDiscovery")}
            onClick={() => setView("deep-discovery")}
          />
          <NavButton
            active={view === "settings"}
            label={t("settings")}
            onClick={() => setView("settings")}
          />
        </nav>
        <div className="sidebar-bottom">
          <label className="locale-switch">
            <span>{t("language")}</span>
            <select
              value={locale}
              onChange={(event) => setLocale(event.target.value as "zh-CN" | "en-US")}
            >
              <option value="zh-CN">简体中文</option>
              <option value="en-US">English</option>
            </select>
          </label>
          <p className="privacy-note">{t("offlineNote")}</p>
        </div>
      </aside>
      <main className="content">
        <div className="top-meta">
          <span className="offline-pill"><i aria-hidden="true" />{t("offlineNote")}</span>
          <span>
            {snapshot.source === "cached" ? t("cachedSnapshot") : t("refreshedSnapshot")} ·{" "}
            {formatSnapshotTime(snapshot.scannedAt, locale)}
          </span>
          <button
            className="refresh-button"
            type="button"
            disabled={inventory.refreshing}
            aria-busy={inventory.refreshing}
            onClick={() => void inventory.refresh()}
          >
            {inventory.refreshing ? t("refreshing") : t("refresh")}
          </button>
        </div>
        {inventory.refreshFailed && (
          <p className="inline-notice" role="status">{t("refreshFailed")}</p>
        )}
        {view === "overview" && (
          <Dashboard
            snapshot={snapshot}
            skills={inventory.skills.data}
            mcp={inventory.mcp.data}
            t={t}
            onAgent={openAgent}
            onAttention={openAttention}
          />
        )}
        {view === "agent" && selectedAgent && (
          <AgentDetail
            agent={selectedAgent}
            skills={inventory.skills.data}
            mcp={inventory.mcp.data}
            matrix={inventory.matrix.data}
            t={t}
            onBack={() => setView("overview")}
          />
        )}
        {view === "skills" && (
          <SkillBrowser
            resource={inventory.skills}
            selectedId={skillId}
            onSelectId={setSkillId}
            client={client}
            t={t}
          />
        )}
        {view === "mcp" && (
          <McpBrowser
            resource={inventory.mcp}
            selectedId={mcpId}
            onSelectId={setMcpId}
            t={t}
          />
        )}
        {view === "matrix" && (
          <CapabilityMatrix resource={inventory.matrix} t={t} />
        )}
        {view === "projects" && (
          <ProjectBrowser
            skills={inventory.skills}
            mcp={inventory.mcp}
            t={t}
          />
        )}
        {view === "deep-discovery" && (
          <DeepDiscovery client={client} onCompleted={inventory.reload} t={t} />
        )}
        {view === "settings" && (
          <Settings client={client} onCleared={inventory.reload} t={t} />
        )}
      </main>
    </div>
  );
}

function NavButton({
  active,
  label,
  count,
  onClick,
}: {
  active: boolean;
  label: string;
  count?: number;
  onClick: () => void;
}) {
  return (
    <button
      className={`nav-item ${active ? "nav-item--active" : ""}`}
      type="button"
      aria-current={active ? "page" : undefined}
      onClick={onClick}
    >
      <span>{label}</span>
      {count !== undefined && <b>{count}</b>}
    </button>
  );
}

function formatSnapshotTime(value: string, locale: string) {
  return new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(new Date(value));
}
