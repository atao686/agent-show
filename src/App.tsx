import { useEffect, useMemo, useState } from "react";
import type { SnapshotClient } from "./snapshot/client";
import type {
  AgentPresence,
  AgentRuntimeDto,
  ScanSnapshotDto,
  SkillInventoryDto,
  SkillPreviewDto,
} from "./snapshot/types";
import "./styles.css";

const presenceLabels: Record<AgentPresence, string> = {
  "command-available": "命令可用",
  "installation-found": "发现安装",
  "config-only": "仅有配置",
  candidate: "候选项",
  "not-found": "未发现",
};

function formatSnapshotTime(value: string) {
  const formatted = new Intl.DateTimeFormat("zh-CN", {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(new Date(value));

  return formatted.replaceAll("/", "-");
}

function AgentCard({
  agent,
  selected,
  onSelect,
}: {
  agent: AgentRuntimeDto;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      className={`agent-card ${selected ? "agent-card--selected" : ""}`}
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
    >
      <span className="agent-card__topline">
        <span className="agent-card__monogram" aria-hidden="true">
          {agent.name.slice(0, 1)}
        </span>
        <span className={`presence presence--${agent.presence}`}>
          {presenceLabels[agent.presence]}
        </span>
      </span>
      <strong>{agent.name}</strong>
      <span className="agent-card__counts">
        <span>{agent.installations.length} 安装</span>
        <span>{agent.skillCount} Skills</span>
        <span>{agent.mcpCount} MCP</span>
      </span>
      <span className="agent-card__foot">
        {agent.warningCount > 0
          ? `${agent.warningCount} 项需要注意`
          : "未发现异常"}
      </span>
    </button>
  );
}

export function App({ client }: { client: SnapshotClient }) {
  const [snapshot, setSnapshot] = useState<ScanSnapshotDto>();
  const [selectedId, setSelectedId] = useState<string>();
  const [error, setError] = useState<string>();
  const [view, setView] = useState<"agents" | "skills">("agents");
  const [skills, setSkills] = useState<SkillInventoryDto>();
  const [skillsError, setSkillsError] = useState<string>();
  const [preview, setPreview] = useState<SkillPreviewDto>();
  const [previewError, setPreviewError] = useState<string>();
  const [previewLoading, setPreviewLoading] = useState(false);

  useEffect(() => {
    let alive = true;

    async function loadAndRefresh() {
      try {
        const cachedSnapshot = await client.getSnapshot();
        if (!alive) return;
        setSnapshot(cachedSnapshot);
        setSelectedId(cachedSnapshot.agents[0]?.id);
      } catch {
        if (alive) setError("无法读取本机快照");
        return;
      }

      try {
        await client.runQuickDiscovery();
        const refreshedSnapshot = await client.getSnapshot();
        if (alive) setSnapshot(refreshedSnapshot);
        try {
          const refreshedSkills = await client.getSkillInventory();
          if (alive) setSkills(refreshedSkills);
        } catch {
          // Skill inventory can still be retried explicitly from its navigation item.
        }
      } catch {
        // A refresh failure must not discard the already displayed cache.
      }
    }

    void loadAndRefresh();

    return () => {
      alive = false;
    };
  }, [client]);

  const selectedAgent = useMemo(
    () => snapshot?.agents.find((agent) => agent.id === selectedId),
    [selectedId, snapshot],
  );

  async function openSkills() {
    setView("skills");
    setSkillsError(undefined);
    if (skills) return;
    try {
      setSkills(await client.getSkillInventory());
    } catch {
      setSkillsError("无法读取 Skill 资产");
    }
  }

  async function openPreview(occurrenceId: number) {
    setPreview(undefined);
    setPreviewError(undefined);
    setPreviewLoading(true);
    try {
      setPreview(await client.previewSkill(occurrenceId));
    } catch (reason) {
      setPreviewError(
        typeof reason === "string" ? reason : "无法预览这个 Skill，请刷新后重试",
      );
    } finally {
      setPreviewLoading(false);
    }
  }

  if (error) {
    return (
      <main className="center-state">
        <p role="alert">{error}</p>
      </main>
    );
  }

  if (!snapshot) {
    return (
      <main className="center-state">
        <p>正在读取本机快照…</p>
      </main>
    );
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#top" aria-label="Agent Show 首页">
          <span className="brand__mark">AS</span>
          <span>
            <strong>Agent Show</strong>
            <small>本机 Agent 资产浏览器</small>
          </span>
        </a>
        <nav aria-label="主导航">
          <button
            className={`nav-item ${view === "agents" ? "nav-item--active" : ""}`}
            type="button"
            onClick={() => setView("agents")}
          >
            Agent
          </button>
          <button
            className={`nav-item ${view === "skills" ? "nav-item--active" : ""}`}
            type="button"
            onClick={() => void openSkills()}
          >
            Skills
          </button>
          <span className="nav-item nav-item--disabled">MCP Servers</span>
          <span className="nav-item nav-item--disabled">能力矩阵</span>
        </nav>
        <p className="privacy-note">只读 · 离线 · 不运行 Agent</p>
      </aside>

      <main className="content" id="top">
        {view === "agents" ? (
          <>
        <header className="page-header">
          <div>
            <p className="eyebrow">LOCAL INVENTORY</p>
            <h1 id="agents">本机 Agent</h1>
            <p className="subtitle">
              看清这台电脑上有哪些 Agent，以及证据从哪里来。
            </p>
          </div>
          <div className="snapshot-meta">
            <span className="live-dot" aria-hidden="true" />
            缓存快照 · {formatSnapshotTime(snapshot.scannedAt)}
          </div>
        </header>

        <section className="agent-grid" aria-label="Agent Runtime 列表">
          {snapshot.agents.map((agent) => (
            <AgentCard
              key={agent.id}
              agent={agent}
              selected={agent.id === selectedId}
              onSelect={() => setSelectedId(agent.id)}
            />
          ))}
        </section>

        <section className="detail-panel" aria-live="polite">
          <div className="detail-panel__header">
            <div>
              <p className="eyebrow">DISCOVERY EVIDENCE</p>
              <h2>{selectedAgent?.name ?? "选择一个 Agent"}</h2>
            </div>
            {selectedAgent && (
              <span className={`presence presence--${selectedAgent.presence}`}>
                {presenceLabels[selectedAgent.presence]}
              </span>
            )}
          </div>

          {selectedAgent?.evidence.length ? (
            <div className="evidence-list">
              {selectedAgent.evidence.map((item) => (
                <article className="evidence-row" key={`${item.kind}-${item.path}`}>
                  <span className="evidence-kind">{item.kind}</span>
                  <div>
                    <strong>{item.detail}</strong>
                    <code>{item.path}</code>
                  </div>
                </article>
              ))}
            </div>
          ) : (
            <p className="empty-evidence">
              尚未发现可验证证据。这不代表该 Agent 明确不可安装。
            </p>
          )}
        </section>
          </>
        ) : (
          <section className="skills-panel" aria-labelledby="skills-heading">
            <header className="page-header">
              <div>
                <p className="eyebrow">SKILL INVENTORY</p>
                <h1 id="skills-heading">本机 Skills</h1>
                <p className="subtitle">只读查看来源、作用域、有效性与正文预览。</p>
              </div>
            </header>
            {skillsError ? (
              <p role="alert" className="empty-evidence">{skillsError}</p>
            ) : !skills ? (
              <p className="empty-evidence">正在读取 Skill 资产…</p>
            ) : skills.assets.length === 0 ? (
              <p className="empty-evidence">尚未发现标准位置中的 Skill。</p>
            ) : (
              <div className="skill-layout">
                <div className="skill-list" aria-label="Skill 资产列表">
                  {skills.assets.map((skill) => (
                    <article className="skill-card" key={skill.id}>
                      <div>
                        <strong>{skill.name}</strong>
                        {skill.hasNameConflict && <span className="conflict">同名冲突</span>}
                        <p>{skill.description ?? "没有可展示的描述"}</p>
                      </div>
                      {skill.occurrences.map((occurrence) => (
                        <div className="occurrence" key={occurrence.id}>
                          <span>{occurrence.scope === "user" ? "用户作用域" : "项目作用域"}</span>
                          <span>{occurrence.validity}</span>
                          <code>{occurrence.sourcePath}</code>
                          <button type="button" onClick={() => void openPreview(occurrence.id)}>
                            预览 SKILL.md
                          </button>
                        </div>
                      ))}
                    </article>
                  ))}
                </div>
                <aside className="preview-panel" aria-live="polite">
                  {previewLoading ? (
                    <p>正在读取预览…</p>
                  ) : previewError ? (
                    <p role="alert">{previewError}</p>
                  ) : preview ? (
                    <>
                      <h2>{preview.name}</h2>
                      <code>{preview.sourcePath}</code>
                      <pre>{preview.content}</pre>
                    </>
                  ) : (
                    <p>选择一个发现实例查看只读正文。</p>
                  )}
                </aside>
              </div>
            )}
          </section>
        )}
      </main>
    </div>
  );
}
