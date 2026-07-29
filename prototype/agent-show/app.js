/*
 * THROWAWAY UI PROTOTYPE
 * Question: “Agent Show 首页与核心浏览流程应该长什么样？”
 * Three variants on /prototype/agent-show/, switchable via ?variant=A|B|C.
 */

const state = {
  snapshot: {
    capturedAt: "2026-07-29 10:42",
    refresh: "快速发现已完成 · 1.8s",
    projects: 3,
    warnings: 3,
    offline: true,
  },
  agents: [
    {
      id: "codex",
      name: "Codex",
      monogram: "CX",
      status: "command",
      statusLabel: "命令可用",
      path: "D:\\dev\\npm-global\\codex.cmd",
      version: "包记录 0.139.0",
      skills: 4,
      mcps: 2,
      projects: 2,
      accent: "#7c5cff",
      evidence: [
        ["PATH 命中", "D:\\dev\\npm-global\\codex.cmd", "高置信"],
        ["用户配置", "C:\\Users\\Administrator\\.codex\\config.toml", "高置信"],
        ["Skill 目录", "C:\\Users\\Administrator\\.codex\\skills", "高置信"],
      ],
    },
    {
      id: "kimi",
      name: "Kimi CLI",
      monogram: "KM",
      status: "command",
      statusLabel: "命令可用",
      path: "D:\\agent\\kimi-code\\bin\\kimi.exe",
      version: "文件版本未知",
      skills: 0,
      mcps: 0,
      projects: 0,
      accent: "#00a67d",
      evidence: [
        ["PATH 命中", "D:\\agent\\kimi-code\\bin\\kimi.exe", "高置信"],
        ["可执行文件", "kimi.exe", "高置信"],
      ],
    },
    {
      id: "claude",
      name: "Claude Code",
      monogram: "CL",
      status: "config",
      statusLabel: "仅有配置",
      path: "C:\\Users\\Administrator\\.claude",
      version: "无法判断",
      skills: 14,
      mcps: 0,
      projects: 1,
      accent: "#d97757",
      evidence: [
        ["用户配置", "C:\\Users\\Administrator\\.claude", "高置信"],
        ["Skill 目录", "C:\\Users\\Administrator\\.claude\\skills", "高置信"],
        ["命令解析", "未找到 claude", "缺失"],
      ],
    },
    {
      id: "opencode",
      name: "OpenCode",
      monogram: "OC",
      status: "missing",
      statusLabel: "未发现",
      path: "没有发现证据",
      version: "—",
      skills: 0,
      mcps: 0,
      projects: 0,
      accent: "#6b7280",
      evidence: [
        ["命令解析", "未找到 opencode", "缺失"],
        ["标准配置", "未找到 ~/.config/opencode", "缺失"],
      ],
    },
  ],
  assets: [
    { id: "pdf", type: "Skill", name: "pdf", scope: "用户", validity: "有效", codex: "visible", kimi: "unknown", claude: "visible", opencode: "compatible" },
    { id: "documents", type: "Skill", name: "documents", scope: "用户", validity: "有效", codex: "visible", kimi: "unknown", claude: "visible", opencode: "compatible" },
    { id: "grilling", type: "Skill", name: "grilling", scope: "用户", validity: "有效", codex: "visible", kimi: "unknown", claude: "visible", opencode: "compatible" },
    { id: "prototype", type: "Skill", name: "prototype", scope: "用户", validity: "警告", codex: "visible", kimi: "unknown", claude: "visible", opencode: "compatible" },
    { id: "domain", type: "Skill", name: "domain-modeling", scope: "agent-show", validity: "冲突", codex: "compatible", kimi: "unknown", claude: "visible", opencode: "unknown" },
    { id: "node", type: "MCP", name: "node_repl", scope: "用户", validity: "有效", codex: "visible", kimi: "unknown", claude: "compatible", opencode: "compatible" },
    { id: "dbx", type: "MCP", name: "dbx", scope: "用户", validity: "有效", codex: "visible", kimi: "unknown", claude: "compatible", opencode: "compatible" },
    { id: "github", type: "MCP", name: "github", scope: "agent-show", validity: "警告", codex: "compatible", kimi: "unknown", claude: "visible", opencode: "compatible" },
  ],
  issues: [
    { severity: "high", title: "同名 Skill 内容不同", detail: "domain-modeling · 用户 / agent-show", count: 2 },
    { severity: "medium", title: "Agent 仅有配置", detail: "Claude Code 未找到可执行命令", count: 1 },
    { severity: "low", title: "静态有效性警告", detail: "2 个资产缺少可选元数据", count: 2 },
  ],
};

const variants = {
  A: "Agent 指挥台",
  B: "能力矩阵",
  C: "证据浏览器",
};

const matrixLabels = {
  visible: ["当前可见", "●"],
  compatible: ["理论兼容", "◌"],
  incompatible: ["不兼容", "×"],
  unknown: ["未知", "·"],
};

let selectedAgent = "codex";
let selectedAsset = "pdf";

function getVariant() {
  const candidate = new URLSearchParams(location.search).get("variant")?.toUpperCase();
  return variants[candidate] ? candidate : "A";
}

function setVariant(next) {
  const params = new URLSearchParams(location.search);
  params.set("variant", next);
  history.replaceState({}, "", `${location.pathname}?${params.toString()}`);
  render();
}

function cycleVariant(direction) {
  const keys = Object.keys(variants);
  const current = keys.indexOf(getVariant());
  setVariant(keys[(current + direction + keys.length) % keys.length]);
}

function statusDot(agent) {
  return `<span class="status-dot status-${agent.status}"></span>`;
}

function statusPill(agent) {
  return `<span class="status-pill status-${agent.status}">${statusDot(agent)}${agent.statusLabel}</span>`;
}

function shell(content, className = "") {
  return `
    <div class="prototype-frame ${className}">
      <div class="prototype-ribbon">THROWAWAY PROTOTYPE · READ-ONLY SAMPLE DATA</div>
      ${content}
      ${switcher()}
    </div>
  `;
}

function switcher() {
  const current = getVariant();
  return `
    <div class="prototype-switcher" role="navigation" aria-label="Prototype variants">
      <button data-cycle="-1" aria-label="Previous variant">←</button>
      <div class="variant-copy">
        <span>方案 ${current}</span>
        <strong>${variants[current]}</strong>
      </div>
      <button data-cycle="1" aria-label="Next variant">→</button>
    </div>
  `;
}

function brand(compact = false) {
  return `
    <div class="brand ${compact ? "brand-compact" : ""}">
      <div class="brand-mark"><span></span><span></span><span></span></div>
      <div><strong>Agent Show</strong><small>本机 Agent 资产浏览器</small></div>
    </div>
  `;
}

function topMeta() {
  return `
    <div class="top-meta">
      <span class="offline"><i></i>完全离线</span>
      <span>快照 ${state.snapshot.capturedAt}</span>
      <button class="quiet-button" data-rescan>↻ 重新扫描</button>
      <button class="primary-button">深度扫描</button>
    </div>
  `;
}

function variantA() {
  const selected = state.agents.find((agent) => agent.id === selectedAgent) || state.agents[0];
  const agentCards = state.agents.map((agent) => `
    <button class="agent-card ${agent.id === selected.id ? "selected" : ""}" data-agent="${agent.id}" style="--agent-accent:${agent.accent}">
      <div class="agent-card-head">
        <span class="agent-monogram">${agent.monogram}</span>
        ${statusPill(agent)}
      </div>
      <div class="agent-card-title">
        <h3>${agent.name}</h3>
        <span>${agent.version}</span>
      </div>
      <p class="path-line">${agent.path}</p>
      <div class="agent-counts">
        <span><b>${agent.skills}</b> Skills</span>
        <span><b>${agent.mcps}</b> MCP</span>
        <span><b>${agent.projects}</b> 项目</span>
      </div>
      <div class="card-arrow">查看证据 →</div>
    </button>
  `).join("");

  const evidence = selected.evidence.map(([kind, value, confidence]) => `
    <div class="evidence-row">
      <span>${kind}</span>
      <code>${value}</code>
      <em class="${confidence === "缺失" ? "missing" : ""}">${confidence}</em>
    </div>
  `).join("");

  const issues = state.issues.map((issue) => `
    <div class="issue-row severity-${issue.severity}">
      <span class="issue-icon">${issue.severity === "high" ? "!" : issue.severity === "medium" ? "△" : "i"}</span>
      <div><strong>${issue.title}</strong><small>${issue.detail}</small></div>
      <b>${issue.count}</b>
    </div>
  `).join("");

  return shell(`
    <div class="a-layout">
      <aside class="a-sidebar">
        ${brand()}
        <nav>
          <button class="active"><span>⌂</span>概览</button>
          <button><span>◆</span>Agents <b>4</b></button>
          <button><span>▦</span>能力矩阵</button>
          <button><span>◇</span>Skills <b>18</b></button>
          <button><span>⬡</span>MCP <b>3</b></button>
          <button><span>⌘</span>项目 <b>3</b></button>
        </nav>
        <div class="sidebar-bottom">
          <button><span>⚙</span>设置</button>
          <div class="snapshot-mini"><i></i><div><b>${state.snapshot.refresh}</b><small>无网络连接</small></div></div>
        </div>
      </aside>
      <main class="a-main">
        <header>
          <div><p class="eyebrow">LOCAL ASSET OVERVIEW</p><h1>你的 Agent，一眼看清。</h1><p>发现安装证据、能力资产与项目作用域；只读，不接管。</p></div>
          ${topMeta()}
        </header>
        <section class="summary-strip">
          <div><b>2</b><span>命令可用</span></div>
          <div><b>1</b><span>仅有配置</span></div>
          <div><b>18</b><span>逻辑 Skills</span></div>
          <div><b>3</b><span>MCP Servers</span></div>
          <div class="has-warning"><b>3</b><span>需要注意</span></div>
        </section>
        <div class="a-content-grid">
          <section class="agent-section">
            <div class="section-heading"><div><span>AGENT RUNTIMES</span><h2>本机 Agent</h2></div><button>查看全部 →</button></div>
            <div class="agent-grid">${agentCards}</div>
          </section>
          <aside class="attention-panel">
            <div class="section-heading"><div><span>ATTENTION</span><h2>需要注意</h2></div></div>
            ${issues}
          </aside>
        </div>
        <section class="selected-evidence">
          <div class="section-heading"><div><span>DISCOVERY EVIDENCE</span><h2>${selected.name} · 发现证据</h2></div><span>${selected.statusLabel}</span></div>
          <div class="evidence-table">${evidence}</div>
        </section>
      </main>
    </div>
  `, "variant-a");
}

function matrixCell(asset, agent) {
  const value = asset[agent.id];
  const [label, symbol] = matrixLabels[value];
  return `<button class="matrix-cell matrix-${value}" title="${label}" data-asset="${asset.id}"><span>${symbol}</span><small>${label}</small></button>`;
}

function variantB() {
  const selected = state.assets.find((asset) => asset.id === selectedAsset) || state.assets[0];
  const rows = state.assets.map((asset) => `
    <tr class="${asset.id === selected.id ? "selected" : ""}">
      <td>
        <button class="asset-name" data-asset="${asset.id}">
          <span class="asset-type type-${asset.type.toLowerCase()}">${asset.type === "Skill" ? "S" : "M"}</span>
          <span><strong>${asset.name}</strong><small>${asset.type} · ${asset.scope}</small></span>
        </button>
      </td>
      ${state.agents.map((agent) => `<td>${matrixCell(asset, agent)}</td>`).join("")}
      <td><span class="validity validity-${asset.validity}">${asset.validity}</span></td>
    </tr>
  `).join("");

  const relationList = state.agents.map((agent) => {
    const [label, symbol] = matrixLabels[selected[agent.id]];
    return `<div class="relation-item matrix-${selected[agent.id]}"><span>${symbol}</span><div><strong>${agent.name}</strong><small>${label}</small></div></div>`;
  }).join("");

  return shell(`
    <div class="b-layout">
      <header class="b-header">
        ${brand(true)}
        <nav><button>Agents</button><button class="active">能力矩阵</button><button>资产</button><button>项目</button></nav>
        ${topMeta()}
      </header>
      <main class="b-main">
        <section class="b-intro">
          <div><p class="eyebrow">CAPABILITY RELATIONSHIPS</p><h1>谁能看到什么？</h1><p>实心是当前事实，空心是理论兼容。名称相同，不代表内容相同。</p></div>
          <div class="legend">
            <span class="matrix-visible">● 当前可见</span>
            <span class="matrix-compatible">◌ 理论兼容</span>
            <span class="matrix-incompatible">× 不兼容</span>
            <span class="matrix-unknown">· 未知</span>
          </div>
        </section>
        <section class="b-workspace">
          <div class="matrix-panel">
            <div class="matrix-toolbar">
              <div class="segmented"><button class="active">全部 8</button><button>Skills 5</button><button>MCP 3</button></div>
              <div class="matrix-filters"><button>作用域：全部⌄</button><button>有效性：全部⌄</button><label>⌕ <input placeholder="筛选资产…" /></label></div>
            </div>
            <div class="table-scroll">
              <table class="capability-table">
                <thead><tr>
                  <th>能力资产</th>
                  ${state.agents.map((agent) => `<th><span class="table-monogram" style="--agent-accent:${agent.accent}">${agent.monogram}</span><small>${agent.name}</small></th>`).join("")}
                  <th>有效性</th>
                </tr></thead>
                <tbody>${rows}</tbody>
              </table>
            </div>
          </div>
          <aside class="asset-inspector">
            <div class="inspector-kicker">${selected.type.toUpperCase()} · ${selected.scope}作用域</div>
            <h2>${selected.name}</h2>
            <div class="inspector-validity"><span class="validity validity-${selected.validity}">${selected.validity}</span><code>sha256:9f3a…c81d</code></div>
            <p>${selected.type === "Skill" ? "可复用的本机 Agent 指令能力包。当前显示逻辑资产与各 Agent 的可见/兼容关系。" : "通过 Model Context Protocol 提供外部能力。仅展示已经脱敏的配置摘要。"}</p>
            <h3>Agent 关系</h3>
            <div class="relation-list">${relationList}</div>
            <h3>发现实例</h3>
            <div class="occurrence"><span>用户作用域</span><code>C:\\Users\\Administrator\\.agents\\skills\\${selected.name}</code></div>
            <button class="wide-quiet">查看完整证据链 →</button>
          </aside>
        </section>
      </main>
    </div>
  `, "variant-b");
}

function variantC() {
  const selected = state.agents.find((agent) => agent.id === selectedAgent) || state.agents[0];
  const agentTree = state.agents.map((agent) => `
    <button class="tree-agent ${agent.id === selected.id ? "selected" : ""}" data-agent="${agent.id}">
      <span class="tree-chevron">${agent.id === selected.id ? "⌄" : "›"}</span>
      <span class="agent-monogram small" style="--agent-accent:${agent.accent}">${agent.monogram}</span>
      <span><strong>${agent.name}</strong><small>${agent.statusLabel}</small></span>
      <b>${agent.skills + agent.mcps}</b>
    </button>
    ${agent.id === selected.id ? `
      <div class="tree-children">
        <button class="active">◉ 发现证据 <b>${agent.evidence.length}</b></button>
        <button>◇ Skills <b>${agent.skills}</b></button>
        <button>⬡ MCP <b>${agent.mcps}</b></button>
        <button>⌘ 项目 <b>${agent.projects}</b></button>
      </div>` : ""}
  `).join("");

  const evidenceRows = selected.evidence.map(([kind, value, confidence], index) => `
    <button class="c-evidence-row ${index === 0 ? "selected" : ""}">
      <span class="evidence-symbol">${confidence === "缺失" ? "○" : "●"}</span>
      <span><strong>${kind}</strong><code>${value}</code></span>
      <em class="${confidence === "缺失" ? "missing" : ""}">${confidence}</em>
    </button>
  `).join("");

  return shell(`
    <div class="c-layout">
      <header class="c-titlebar">
        ${brand(true)}
        <div class="breadcrumb"><span>本机</span><i>›</i><span>Agents</span><i>›</i><strong>${selected.name}</strong></div>
        <label class="command-search"><kbd>Ctrl K</kbd><input placeholder="搜索 Agent、路径或能力…" /></label>
        <span class="offline"><i></i>离线</span>
      </header>
      <div class="c-body">
        <aside class="c-tree">
          <div class="tree-heading"><span>ASSET SOURCES</span><button>•••</button></div>
          <button class="tree-root"><span>▣</span><strong>这台电脑</strong><b>4</b></button>
          <div class="tree-list">${agentTree}</div>
          <div class="tree-section">
            <span>作用域</span>
            <button><i class="scope-dot user"></i>用户作用域 <b>21</b></button>
            <button><i class="scope-dot project"></i>项目作用域 <b>5</b></button>
          </div>
          <div class="c-tree-bottom"><button data-rescan>↻ 快速发现</button><button>⌕ 深度发现</button></div>
        </aside>
        <main class="c-center">
          <div class="c-agent-hero" style="--agent-accent:${selected.accent}">
            <span class="agent-monogram large">${selected.monogram}</span>
            <div><p>AGENT RUNTIME</p><h1>${selected.name}</h1><div>${statusPill(selected)}<span>${selected.version}</span></div></div>
            <button>复制摘要</button>
          </div>
          <div class="c-tabs"><button class="active">证据链</button><button>Skills <b>${selected.skills}</b></button><button>MCP <b>${selected.mcps}</b></button><button>项目 <b>${selected.projects}</b></button></div>
          <div class="c-list-head"><span>发现来源</span><span>${selected.evidence.length} 条证据 · 按置信度排序</span></div>
          <div class="c-evidence-list">${evidenceRows}</div>
          <div class="c-callout">
            <span>只读边界</span>
            <p>这些结果来自本机静态证据。Agent Show 没有执行 ${selected.name}，也没有修改任何配置。</p>
          </div>
        </main>
        <aside class="c-inspector">
          <div class="inspector-title"><span>INSPECTOR</span><button>×</button></div>
          <section><label>证据类型</label><strong>${selected.evidence[0][0]}</strong></section>
          <section><label>解析结果</label><span class="validity validity-有效">有效</span></section>
          <section><label>位置</label><code>${selected.evidence[0][1]}</code><button class="copy-button">复制路径</button></section>
          <section><label>说明</label><p>系统命令解析直接命中该位置，因此这是高置信度的运行时安装证据。</p></section>
          <section><label>关联状态</label>
            <div class="mini-facts"><span>命令可用<b>是</b></span><span>可见 Skills<b>${selected.skills}</b></span><span>MCP Servers<b>${selected.mcps}</b></span></div>
          </section>
          <div class="inspector-footer"><span>快照 ${state.snapshot.capturedAt}</span><small>${state.snapshot.refresh}</small></div>
        </aside>
      </div>
    </div>
  `, "variant-c");
}

function render() {
  const app = document.querySelector("#app");
  const variant = getVariant();
  app.innerHTML = variant === "A" ? variantA() : variant === "B" ? variantB() : variantC();
  bindInteractions();
}

function bindInteractions() {
  document.querySelectorAll("[data-cycle]").forEach((button) => {
    button.addEventListener("click", () => cycleVariant(Number(button.dataset.cycle)));
  });
  document.querySelectorAll("[data-agent]").forEach((button) => {
    button.addEventListener("click", () => {
      selectedAgent = button.dataset.agent;
      render();
    });
  });
  document.querySelectorAll("[data-asset]").forEach((button) => {
    button.addEventListener("click", () => {
      selectedAsset = button.dataset.asset;
      render();
    });
  });
  document.querySelectorAll("[data-rescan]").forEach((button) => {
    button.addEventListener("click", () => {
      button.textContent = "✓ 快速发现完成";
      button.classList.add("scan-done");
    });
  });
}

document.addEventListener("keydown", (event) => {
  const tag = document.activeElement?.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || document.activeElement?.isContentEditable) return;
  if (event.key === "ArrowLeft") cycleVariant(-1);
  if (event.key === "ArrowRight") cycleVariant(1);
});

window.addEventListener("popstate", render);
render();
