import type { Translator } from "../i18n";
import { presenceKey, scopeKey, validityKey } from "../i18n";
import type {
  AgentRuntimeDto,
  CapabilityMatrixDto,
  McpInventoryDto,
  SkillInventoryDto,
} from "../snapshot/types";
import { SectionTitle } from "./Dashboard";

export function AgentDetail({
  agent,
  skills,
  mcp,
  matrix,
  t,
  onBack,
}: {
  agent: AgentRuntimeDto;
  skills?: SkillInventoryDto;
  mcp?: McpInventoryDto;
  matrix?: CapabilityMatrixDto;
  t: Translator;
  onBack: () => void;
}) {
  const visibleSkills = (skills?.assets ?? []).flatMap((asset) =>
    asset.occurrences
      .filter((occurrence) => occurrence.agentIds.includes(agent.id))
      .map((occurrence) => ({ asset, occurrence })),
  );
  const visibleMcp = (mcp?.assets ?? []).flatMap((asset) =>
    asset.occurrences
      .filter((occurrence) => occurrence.agentIds.includes(agent.id))
      .map((occurrence) => ({ asset, occurrence })),
  );
  const compatibleNotVisible = (matrix?.rows ?? []).filter(
    (row) =>
      row.cells.find((cell) => cell.agentId === agent.id)?.relation === "compatible",
  );
  const incompatibleCount = (matrix?.rows ?? []).filter(
    (row) =>
      row.cells.find((cell) => cell.agentId === agent.id)?.relation === "incompatible",
  ).length;
  const unknownCount = (matrix?.rows ?? []).filter(
    (row) =>
      row.cells.find((cell) => cell.agentId === agent.id)?.relation === "unknown",
  ).length;

  return (
    <section aria-labelledby="agent-detail-heading">
      <button className="back-button" type="button" onClick={onBack}>
        ← {t("backToOverview")}
      </button>
      <header className="detail-hero">
        <div className="detail-hero__mark" aria-hidden="true">
          {agent.name.slice(0, 2).toUpperCase()}
        </div>
        <div>
          <p className="eyebrow">{t("agents")}</p>
          <h1 id="agent-detail-heading">{agent.name}</h1>
          <span className={`presence presence--${agent.presence}`}>
            {t(presenceKey(agent.presence))}
          </span>
        </div>
      </header>
      <p className="boundary-note">{t("currentFactsOnly")}</p>
      <div className="detail-columns">
        <section className="surface-card">
          <SectionTitle kicker={t("installations")} title={t("installations")} />
          {agent.installations.length === 0 ? (
            <p className="empty-state">{t("noInstallations")}</p>
          ) : (
            <div className="record-list">
              {agent.installations.map((installation) => (
                <article className="record" key={installation.path}>
                  <strong>
                    {installation.selectedByPath
                      ? t("selectedByPath")
                      : t("otherInstall")}
                  </strong>
                  <code>{installation.path}</code>
                  {installation.version && <small>{installation.version}</small>}
                </article>
              ))}
            </div>
          )}
        </section>
        <section className="surface-card">
          <SectionTitle
            kicker={t("discoveryEvidence")}
            title={t("discoveryEvidence")}
          />
          {agent.evidence.length === 0 ? (
            <p className="empty-state">{t("noEvidence")}</p>
          ) : (
            <div className="record-list">
              {agent.evidence.map((item) => (
                <article className="record" key={`${item.kind}-${item.path}`}>
                  <strong>{item.detail}</strong>
                  <small>{item.kind}</small>
                  <code>{item.path}</code>
                </article>
              ))}
            </div>
          )}
        </section>
      </div>
      <section className="surface-card compatibility-section">
        <h2>{t("compatibleNotVisible")}</h2>
        <p className="boundary-note">{t("definitionOnlyNote")}</p>
        {compatibleNotVisible.length === 0 ? (
          <p className="empty-state">{t("noCompatibleNotVisible")}</p>
        ) : (
          <div className="record-list">
            {compatibleNotVisible.map((row) => (
              <article className="record" key={row.assetId}>
                <strong>{row.assetName}</strong>
                <small>{row.assetKind === "skill" ? t("skillKind") : t("mcpKind")}</small>
              </article>
            ))}
          </div>
        )}
        <div className="facts-grid compatibility-summary">
          <span className="fact">
            <span>{t("relationIncompatible")}</span>
            <strong>{incompatibleCount}</strong>
          </span>
          <span className="fact">
            <span>{t("relationUnknown")}</span>
            <strong>{unknownCount}</strong>
          </span>
        </div>
      </section>
      <div className="detail-columns">
        <Visibility
          title={t("visibleSkills")}
          empty={t("noVisibleSkills")}
          rows={visibleSkills.map(({ asset, occurrence }) => ({
            key: `skill:${occurrence.id}`,
            name: asset.name,
            scope: t(scopeKey(occurrence.scope)),
            validity: t(validityKey(occurrence.validity)),
            source: occurrence.sourcePath,
          }))}
        />
        <Visibility
          title={t("visibleMcp")}
          empty={t("noVisibleMcp")}
          rows={visibleMcp.map(({ asset, occurrence }) => ({
            key: `mcp:${occurrence.id}`,
            name: asset.name,
            scope: t(scopeKey(occurrence.scope)),
            validity: t(validityKey(occurrence.validity)),
            source: occurrence.configPath,
          }))}
        />
      </div>
    </section>
  );
}

function Visibility({
  title,
  empty,
  rows,
}: {
  title: string;
  empty: string;
  rows: Array<{
    key: string;
    name: string;
    scope: string;
    validity: string;
    source: string;
  }>;
}) {
  return (
    <section className="surface-card">
      <h2>{title}</h2>
      {rows.length === 0 ? (
        <p className="empty-state">{empty}</p>
      ) : (
        <div className="record-list">
          {rows.map((row) => (
            <article className="record" key={row.key}>
              <strong>{row.name}</strong>
              <small>{row.scope} · {row.validity}</small>
              <code>{row.source}</code>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
