import { useEffect, useMemo, useState } from "react";
import type { Translator } from "../i18n";
import type { ResourceState } from "../inventory/useInventory";
import type {
  McpAssetDto,
  McpInventoryDto,
  SkillAssetDto,
  SkillInventoryDto,
} from "../snapshot/types";
import { SectionTitle } from "./Dashboard";

interface Project {
  key: string;
  displayRoot: string;
}

interface ProjectAsset {
  key: string;
  name: string;
  kind: "skill" | "mcp";
  origin: "direct" | "inherited";
  source: string;
  agentIds: string[];
}

export function normalizeProjectRoot(value: string) {
  return value.trim().replaceAll("/", "\\").replace(/\\+$/, "").toLocaleLowerCase();
}

export function ProjectBrowser({
  skills,
  mcp,
  t,
}: {
  skills: ResourceState<SkillInventoryDto>;
  mcp: ResourceState<McpInventoryDto>;
  t: Translator;
}) {
  const [query, setQuery] = useState("");
  const [selectedKey, setSelectedKey] = useState<string>();
  const projects = useMemo(
    () => collectProjects(skills.data, mcp.data),
    [mcp.data, skills.data],
  );
  const filtered = projects.filter((project) =>
    project.displayRoot.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()),
  );

  useEffect(() => {
    if (!projects.some((project) => project.key === selectedKey)) {
      setSelectedKey(projects[0]?.key);
    }
  }, [projects, selectedKey]);

  const selected = projects.find((project) => project.key === selectedKey);
  const assets = selected
    ? collectProjectAssets(selected.key, skills.data, mcp.data)
    : [];
  const direct = assets.filter((asset) => asset.origin === "direct");
  const inherited = assets.filter((asset) => asset.origin === "inherited");

  return (
    <section aria-labelledby="projects-heading">
      <SectionTitle kicker={t("projects")} title={t("projectViewTitle")} />
      <h1 className="visually-hidden" id="projects-heading">{t("projectViewTitle")}</h1>
      <p className="page-subtitle">{t("projectsSubtitle")}</p>
      {(skills.loading || mcp.loading) && !skills.data && !mcp.data ? (
        <p className="empty-state">{t("snapshotLoading")}</p>
      ) : (skills.error || mcp.error) && !skills.data && !mcp.data ? (
        <p className="empty-state" role="alert">{t("snapshotLoadFailed")}</p>
      ) : projects.length === 0 ? (
        <p className="empty-state">{t("noProjects")}</p>
      ) : (
        <div className="project-workspace">
          <aside className="surface-card project-sidebar">
            <label>
              {t("searchProjects")}
              <input value={query} onChange={(event) => setQuery(event.target.value)} />
            </label>
            <div className="project-list" aria-label={t("projectList")}>
              {filtered.map((project) => (
                <button
                  type="button"
                  className={project.key === selectedKey ? "is-active" : ""}
                  aria-pressed={project.key === selectedKey}
                  onClick={() => setSelectedKey(project.key)}
                  key={project.key}
                >
                  <code>{project.displayRoot}</code>
                </button>
              ))}
            </div>
          </aside>
          {selected && (
            <div>
              <header className="surface-card project-summary">
                <small>{t("projectRoot")}</small>
                <h2>{selected.displayRoot}</h2>
                <strong>{assets.length} {t("effectiveAssets")}</strong>
              </header>
              <div className="detail-columns">
                <ProjectAssetList title={t("directAssets")} rows={direct} t={t} />
                <ProjectAssetList title={t("inheritedAssets")} rows={inherited} t={t} />
              </div>
            </div>
          )}
        </div>
      )}
    </section>
  );
}

function collectProjects(skills?: SkillInventoryDto, mcp?: McpInventoryDto) {
  const projects = new Map<string, Project>();
  for (const asset of [...(skills?.assets ?? []), ...(mcp?.assets ?? [])]) {
    for (const occurrence of asset.occurrences) {
      if (occurrence.scope === "project" && occurrence.projectRoot) {
        const key = normalizeProjectRoot(occurrence.projectRoot);
        if (!projects.has(key)) projects.set(key, { key, displayRoot: occurrence.projectRoot });
      }
    }
  }
  return [...projects.values()].sort((a, b) => a.displayRoot.localeCompare(b.displayRoot));
}

function collectProjectAssets(
  projectKey: string,
  skills?: SkillInventoryDto,
  mcp?: McpInventoryDto,
) {
  const direct = [
    ...skillRows(skills?.assets ?? [], projectKey),
    ...mcpRows(mcp?.assets ?? [], projectKey),
  ];
  const agents = new Set(direct.flatMap((row) => row.agentIds));
  const inherited = [
    ...inheritedSkillRows(skills?.assets ?? [], agents),
    ...inheritedMcpRows(mcp?.assets ?? [], agents),
  ];
  return [...direct, ...inherited];
}

function skillRows(assets: SkillAssetDto[], projectKey: string): ProjectAsset[] {
  return assets.flatMap((asset) =>
    asset.occurrences
      .filter(
        (occurrence) =>
          occurrence.scope === "project" &&
          occurrence.projectRoot &&
          normalizeProjectRoot(occurrence.projectRoot) === projectKey,
      )
      .map((occurrence) => ({
        key: `skill:direct:${occurrence.id}`,
        name: asset.name,
        kind: "skill" as const,
        origin: "direct" as const,
        source: occurrence.sourcePath,
        agentIds: occurrence.agentIds,
      })),
  );
}

function mcpRows(assets: McpAssetDto[], projectKey: string): ProjectAsset[] {
  return assets.flatMap((asset) =>
    asset.occurrences
      .filter(
        (occurrence) =>
          occurrence.scope === "project" &&
          occurrence.projectRoot &&
          normalizeProjectRoot(occurrence.projectRoot) === projectKey,
      )
      .map((occurrence) => ({
        key: `mcp:direct:${occurrence.id}`,
        name: asset.name,
        kind: "mcp" as const,
        origin: "direct" as const,
        source: occurrence.configPath,
        agentIds: occurrence.agentIds,
      })),
  );
}

function inheritedSkillRows(assets: SkillAssetDto[], agents: Set<string>): ProjectAsset[] {
  return assets.flatMap((asset) =>
    asset.occurrences
      .filter(
        (occurrence) =>
          occurrence.scope === "user" &&
          occurrence.agentIds.some((agent) => agents.has(agent)),
      )
      .map((occurrence) => ({
        key: `skill:inherited:${occurrence.id}`,
        name: asset.name,
        kind: "skill" as const,
        origin: "inherited" as const,
        source: occurrence.sourcePath,
        agentIds: occurrence.agentIds.filter((agent) => agents.has(agent)),
      })),
  );
}

function inheritedMcpRows(assets: McpAssetDto[], agents: Set<string>): ProjectAsset[] {
  return assets.flatMap((asset) =>
    asset.occurrences
      .filter(
        (occurrence) =>
          occurrence.scope === "user" &&
          occurrence.agentIds.some((agent) => agents.has(agent)),
      )
      .map((occurrence) => ({
        key: `mcp:inherited:${occurrence.id}`,
        name: asset.name,
        kind: "mcp" as const,
        origin: "inherited" as const,
        source: occurrence.configPath,
        agentIds: occurrence.agentIds.filter((agent) => agents.has(agent)),
      })),
  );
}

function ProjectAssetList({
  title,
  rows,
  t,
}: {
  title: string;
  rows: ProjectAsset[];
  t: Translator;
}) {
  return (
    <section className="surface-card">
      <h2>{title}</h2>
      {rows.length === 0 ? (
        <p className="empty-state">{t("none")}</p>
      ) : (
        <div className="record-list">
          {rows.map((row) => (
            <article className="record" key={row.key}>
              <strong>{row.name}</strong>
              <small>
                {row.kind === "skill" ? t("skillKind") : t("mcpKind")} ·{" "}
                {row.origin === "direct" ? t("direct") : t("inherited")} ·{" "}
                {row.origin === "direct" ? t("projectScope") : t("userScope")}
              </small>
              <code>{row.source}</code>
              <small>{row.agentIds.join(", ")}</small>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
