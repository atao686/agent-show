import { useEffect, useMemo, useState } from "react";
import { VirtualList } from "../components/VirtualList";
import type { MessageKey, Translator } from "../i18n";
import type { ResourceState } from "../inventory/useInventory";
import type {
  CapabilityCellDto,
  CapabilityMatrixDto,
  CapabilityRelation,
  CapabilityRowDto,
} from "../snapshot/types";
import { SectionTitle } from "./Dashboard";

const relationKeys: Record<CapabilityRelation, MessageKey> = {
  visible: "relationVisible",
  compatible: "relationCompatible",
  incompatible: "relationIncompatible",
  unknown: "relationUnknown",
};

export function CapabilityMatrix({
  resource,
  t,
}: {
  resource: ResourceState<CapabilityMatrixDto>;
  t: Translator;
}) {
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState("all");
  const [relation, setRelation] = useState("all");
  const [selectedId, setSelectedId] = useState<string>();
  const [agentIndex, setAgentIndex] = useState(0);

  const rows = useMemo(() => {
    const normalized = query.trim().toLocaleLowerCase();
    return (resource.data?.rows ?? []).filter(
      (row) =>
        (!normalized || row.assetName.toLocaleLowerCase().includes(normalized)) &&
        (kind === "all" || row.assetKind === kind) &&
        (relation === "all" ||
          row.cells.some((cell) => cell.relation === relation)),
    );
  }, [kind, query, relation, resource.data]);

  useEffect(() => {
    if (!rows.some((row) => row.assetId === selectedId)) {
      setSelectedId(rows[0]?.assetId);
    }
  }, [rows, selectedId]);

  const selected = rows.find((row) => row.assetId === selectedId);
  const selectedCell = selected?.cells[agentIndex];

  if (resource.loading && !resource.data) {
    return <p className="empty-state">{t("loadingMatrix")}</p>;
  }
  if (resource.error && !resource.data) {
    return <p className="empty-state" role="alert">{t("loadMatrixFailed")}</p>;
  }

  return (
    <section aria-labelledby="matrix-heading">
      <SectionTitle kicker={t("matrix")} title={t("capabilityMatrixTitle")} />
      <h1 className="visually-hidden" id="matrix-heading">{t("capabilityMatrixTitle")}</h1>
      <p className="page-subtitle">{t("matrixSubtitle")}</p>
      <div className="asset-toolbar asset-toolbar--matrix">
        <label>
          {t("searchCapabilities")}
          <input value={query} onChange={(event) => setQuery(event.target.value)} />
        </label>
        <label>
          {t("allKinds")}
          <select value={kind} onChange={(event) => setKind(event.target.value)}>
            <option value="all">{t("allKinds")}</option>
            <option value="skill">{t("skillKind")}</option>
            <option value="mcp">{t("mcpKind")}</option>
          </select>
        </label>
        <label>
          {t("allRelations")}
          <select
            value={relation}
            onChange={(event) => setRelation(event.target.value)}
          >
            <option value="all">{t("allRelations")}</option>
            {Object.entries(relationKeys).map(([value, key]) => (
              <option value={value} key={value}>{t(key)}</option>
            ))}
          </select>
        </label>
      </div>
      <p className="result-count">{rows.length} {t("results")}</p>
      {(resource.data?.rows.length ?? 0) === 0 ? (
        <p className="empty-state">{t("matrixEmpty")}</p>
      ) : rows.length === 0 ? (
        <p className="empty-state">{t("matrixNoResults")}</p>
      ) : (
        <div className="asset-workspace matrix-workspace">
          <div>
            <div className="matrix-header" aria-hidden="true">
              <span />
              {resource.data?.agents.map((agent, index) => (
                <span className={index === agentIndex ? "is-active" : ""} key={agent.id}>
                  {agent.name}
                </span>
              ))}
            </div>
            <VirtualList
              items={rows}
              selectedKey={selectedId}
              getKey={(row) => row.assetId}
              label={t("matrixList")}
              rowHeight={76}
              onSelect={(row) => setSelectedId(row.assetId)}
              onHorizontalMove={(delta) =>
                setAgentIndex((current) =>
                  Math.max(0, Math.min((resource.data?.agents.length ?? 1) - 1, current + delta)),
                )
              }
              renderItem={(row) => (
                <MatrixRow row={row} agentIndex={agentIndex} t={t} />
              )}
            />
          </div>
          {selected && selectedCell ? (
            <RelationDetail
              row={selected}
              cell={selectedCell}
              agentName={resource.data?.agents[agentIndex]?.name ?? selectedCell.agentId}
              t={t}
            />
          ) : (
            <p className="empty-state">{t("selectCapability")}</p>
          )}
        </div>
      )}
    </section>
  );
}

function MatrixRow({
  row,
  agentIndex,
  t,
}: {
  row: CapabilityRowDto;
  agentIndex: number;
  t: Translator;
}) {
  return (
    <>
      <span className={`asset-type asset-type--${row.assetKind}`}>
        {row.assetKind === "skill" ? "S" : "M"}
      </span>
      <span className="virtual-row__copy">
        <strong>{row.assetName}</strong>
        <small>{row.assetKind === "skill" ? t("skillKind") : t("mcpKind")}</small>
      </span>
      <span className="matrix-cells">
        {row.cells.map((cell, index) => (
          <span
            className={`relation-badge relation-badge--${cell.relation} ${
              index === agentIndex ? "relation-badge--active" : ""
            }`}
            title={t(relationKeys[cell.relation])}
            key={cell.agentId}
          >
            {t(relationKeys[cell.relation])}
          </span>
        ))}
      </span>
    </>
  );
}

function RelationDetail({
  row,
  cell,
  agentName,
  t,
}: {
  row: CapabilityRowDto;
  cell: CapabilityCellDto;
  agentName: string;
  t: Translator;
}) {
  return (
    <aside className="surface-card asset-detail" aria-live="polite">
      <div className="asset-detail__header">
        <span className={`asset-type asset-type--${row.assetKind}`}>
          {row.assetKind === "skill" ? "S" : "M"}
        </span>
        <div>
          <h2>{row.assetName}</h2>
          <p>{agentName}</p>
        </div>
      </div>
      <p className={`relation-callout relation-callout--${cell.relation}`}>
        {t(relationKeys[cell.relation])}
      </p>
      <h3>{t("relationEvidence")}</h3>
      {cell.relation === "visible" ? (
        <>
          <p className="boundary-note">{t("currentVisibilityEvidence")}</p>
          <div className="record-list">
            {cell.occurrences.map((occurrence) => (
              <article className="record" key={occurrence.id}>
                <strong>Occurrence #{occurrence.id}</strong>
                <small>{occurrence.scope}</small>
                {occurrence.projectRoot && <code>{occurrence.projectRoot}</code>}
              </article>
            ))}
          </div>
        </>
      ) : (
        <>
          <p className="boundary-note">{t("notRuntimeVerified")}</p>
          <h3>{t("definitionEvidence")}</h3>
          {cell.definitionSources.length === 0 ? (
            <p className="empty-state">{t("none")}</p>
          ) : (
            <div className="record-list">
              {cell.definitionSources.map((source) => (
                <article className="record" key={source}><code>{source}</code></article>
              ))}
            </div>
          )}
        </>
      )}
    </aside>
  );
}
