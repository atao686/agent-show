import type { Translator } from "../i18n";
import { presenceKey } from "../i18n";
import type {
  AgentRuntimeDto,
  McpInventoryDto,
  ScanSnapshotDto,
  SkillInventoryDto,
} from "../snapshot/types";

export type AttentionTarget =
  | { view: "agent"; id: string }
  | { view: "skills"; id: string }
  | { view: "mcp"; id: string };

interface AttentionItem {
  key: string;
  title:
    | "configOnlyAttention"
    | "warningAttention"
    | "conflictAttention"
    | "invalidAttention"
    | "findingAttention";
  detail: string;
  target: AttentionTarget;
  severity: "high" | "medium" | "low";
}

export function buildAttention(
  snapshot: ScanSnapshotDto,
  skills?: SkillInventoryDto,
  mcp?: McpInventoryDto,
): AttentionItem[] {
  const items: AttentionItem[] = [];
  for (const agent of snapshot.agents) {
    if (agent.presence === "config-only") {
      items.push({
        key: `config:${agent.id}`,
        title: "configOnlyAttention",
        detail: agent.name,
        target: { view: "agent", id: agent.id },
        severity: "medium",
      });
    } else if (agent.warningCount > 0) {
      items.push({
        key: `warning:${agent.id}`,
        title: "warningAttention",
        detail: `${agent.name} · ${agent.warningCount}`,
        target: { view: "agent", id: agent.id },
        severity: "low",
      });
    }
  }
  for (const asset of skills?.assets ?? []) {
    if (asset.hasNameConflict) {
      items.push({
        key: `skill-conflict:${asset.id}`,
        title: "conflictAttention",
        detail: `Skill · ${asset.name}`,
        target: { view: "skills", id: asset.id },
        severity: "high",
      });
    }
    if (asset.occurrences.some((item) => item.validity === "invalid")) {
      items.push({
        key: `skill-invalid:${asset.id}`,
        title: "invalidAttention",
        detail: `Skill · ${asset.name}`,
        target: { view: "skills", id: asset.id },
        severity: "high",
      });
    }
  }
  for (const asset of mcp?.assets ?? []) {
    if (asset.hasNameConflict) {
      items.push({
        key: `mcp-conflict:${asset.id}`,
        title: "conflictAttention",
        detail: `MCP · ${asset.name}`,
        target: { view: "mcp", id: asset.id },
        severity: "high",
      });
    }
    if (asset.occurrences.some((item) => item.validity === "invalid")) {
      items.push({
        key: `mcp-invalid:${asset.id}`,
        title: "invalidAttention",
        detail: `MCP · ${asset.name}`,
        target: { view: "mcp", id: asset.id },
        severity: "high",
      });
    }
  }
  for (const [index, finding] of (mcp?.findings ?? []).entries()) {
    items.push({
      key: `mcp-finding:${finding.agentId}:${finding.configPath}:${index}`,
      title: "findingAttention",
      detail: `${finding.agentId} · ${finding.detail}`,
      target: { view: "mcp", id: "" },
      severity: finding.validity === "invalid" ? "high" : "medium",
    });
  }
  return items;
}

export function Dashboard({
  snapshot,
  skills,
  mcp,
  t,
  onAgent,
  onAttention,
}: {
  snapshot: ScanSnapshotDto;
  skills?: SkillInventoryDto;
  mcp?: McpInventoryDto;
  t: Translator;
  onAgent: (agent: AgentRuntimeDto) => void;
  onAttention: (target: AttentionTarget) => void;
}) {
  const attention = buildAttention(snapshot, skills, mcp);
  const skillCount = skills?.assets.length ?? sum(snapshot.agents, "skillCount");
  const mcpCount = mcp?.assets.length ?? sum(snapshot.agents, "mcpCount");
  const warningCount = snapshot.agents.reduce(
    (total, agent) => total + agent.warningCount,
    0,
  );

  return (
    <>
      <header className="hero">
        <div>
          <p className="eyebrow">{t("localOverview")}</p>
          <h1>{t("heroTitle")}</h1>
          <p>{t("heroSubtitle")}</p>
        </div>
      </header>
      <section className="summary-strip" aria-label={t("localOverview")}>
        <Summary
          value={snapshot.agents.filter((a) => a.presence === "command-available").length}
          label={t("commandAvailableCount")}
        />
        <Summary
          value={snapshot.agents.filter((a) => a.presence === "config-only").length}
          label={t("configOnlyCount")}
        />
        <Summary value={skillCount} label={t("logicalSkills")} />
        <Summary value={mcpCount} label={t("mcpServers")} />
        <Summary value={warningCount} label={t("needsAttention")} warning />
      </section>
      <div className="dashboard-grid">
        <section>
          <SectionTitle kicker={t("agentRuntimes")} title={t("localAgents")} />
          <div className="agent-grid" aria-label={t("localAgents")}>
            {snapshot.agents.map((agent) => (
              <button
                className="agent-card"
                type="button"
                key={agent.id}
                onClick={() => onAgent(agent)}
              >
                <span className="agent-card__head">
                  <span className="agent-mark" aria-hidden="true">
                    {monogram(agent.name)}
                  </span>
                  <span className={`presence presence--${agent.presence}`}>
                    {t(presenceKey(agent.presence))}
                  </span>
                </span>
                <strong>{agent.name}</strong>
                <span className="agent-path">
                  {agent.installations[0]?.path ?? t("noInstallations")}
                </span>
                <span className="agent-counts">
                  <span>{agent.installations.length} {t("installations")}</span>
                  <span>{agent.skillCount} Skills</span>
                  <span>{agent.mcpCount} MCP</span>
                </span>
                <span className="agent-card__action">
                  {agent.warningCount > 0
                    ? `${agent.warningCount} ${t("warnings")}`
                    : t("viewDetails")}
                  <b aria-hidden="true">→</b>
                </span>
              </button>
            ))}
          </div>
        </section>
        <aside className="attention-panel">
          <SectionTitle kicker={t("attention")} title={t("needsAttention")} />
          {attention.length === 0 ? (
            <p className="empty-state">{t("noAttention")}</p>
          ) : (
            <div className="attention-list">
              {attention.map((item) => (
                <button
                  type="button"
                  className={`attention-item attention-item--${item.severity}`}
                  key={item.key}
                  onClick={() => onAttention(item.target)}
                >
                  <span className="attention-icon" aria-hidden="true">
                    {item.severity === "high" ? "!" : item.severity === "medium" ? "△" : "i"}
                  </span>
                  <span>
                    <strong>{t(item.title)}</strong>
                    <small>{item.detail}</small>
                  </span>
                  <b aria-hidden="true">→</b>
                </button>
              ))}
            </div>
          )}
        </aside>
      </div>
    </>
  );
}

function Summary({
  value,
  label,
  warning = false,
}: {
  value: number;
  label: string;
  warning?: boolean;
}) {
  return (
    <div className={warning && value > 0 ? "summary summary--warning" : "summary"}>
      <b>{value}</b>
      <span>{label}</span>
    </div>
  );
}

export function SectionTitle({ kicker, title }: { kicker: string; title: string }) {
  return (
    <div className="section-title">
      <div>
        <span>{kicker}</span>
        <h2>{title}</h2>
      </div>
    </div>
  );
}

function sum(agents: AgentRuntimeDto[], field: "skillCount" | "mcpCount") {
  return agents.reduce((total, agent) => total + agent[field], 0);
}

function monogram(name: string) {
  return name
    .split(/\s+/)
    .map((part) => part[0])
    .join("")
    .slice(0, 2)
    .toUpperCase();
}
