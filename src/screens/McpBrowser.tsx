import { useEffect, useMemo, useState } from "react";
import { VirtualList } from "../components/VirtualList";
import type { Translator } from "../i18n";
import { scopeKey, transportKey, validityKey } from "../i18n";
import type { ResourceState } from "../inventory/useInventory";
import type {
  AssetScope,
  McpAssetDto,
  McpInventoryDto,
  McpTransport,
  StaticValidity,
} from "../snapshot/types";
import { AssetToolbar, Fact, PageHeader } from "./SkillBrowser";

export function McpBrowser({
  resource,
  selectedId,
  onSelectId,
  t,
}: {
  resource: ResourceState<McpInventoryDto>;
  selectedId?: string;
  onSelectId: (id: string) => void;
  t: Translator;
}) {
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<AssetScope | "all">("all");
  const [validity, setValidity] = useState<StaticValidity | "all">("all");
  const [transport, setTransport] = useState<McpTransport | "all">("all");
  const assets = resource.data?.assets ?? [];
  const filtered = useMemo(
    () =>
      assets.filter((asset) => {
        const matchesQuery = asset.name.toLowerCase().includes(query.trim().toLowerCase());
        const matchesScope =
          scope === "all" ||
          asset.occurrences.some((occurrence) => occurrence.scope === scope);
        const matchesValidity =
          validity === "all" ||
          asset.occurrences.some((occurrence) => occurrence.validity === validity);
        return (
          matchesQuery &&
          matchesScope &&
          matchesValidity &&
          (transport === "all" || asset.transport === transport)
        );
      }),
    [assets, query, scope, transport, validity],
  );
  const selected = filtered.find((asset) => asset.id === selectedId) ?? filtered[0];

  useEffect(() => {
    if (selected && selected.id !== selectedId) onSelectId(selected.id);
  }, [onSelectId, selected, selectedId]);

  return (
    <section aria-labelledby="mcp-heading">
      <PageHeader
        kicker={t("mcpInventory")}
        title={t("localMcp")}
        subtitle={t("mcpSubtitle")}
        headingId="mcp-heading"
      />
      <p className="boundary-note">{t("staticOnly")}</p>
      {resource.error && !resource.data ? (
        <p role="alert" className="empty-state">{t("loadMcpFailed")}</p>
      ) : resource.loading && !resource.data ? (
        <p className="empty-state">{t("loadingMcp")}</p>
      ) : assets.length === 0 ? (
        <p className="empty-state">{t("noMcp")}</p>
      ) : (
        <>
          {resource.error && <p role="status" className="inline-notice">{t("loadMcpFailed")}</p>}
          <AssetToolbar
            query={query}
            onQuery={setQuery}
            searchLabel={t("searchMcp")}
            scope={scope}
            onScope={setScope}
            validity={validity}
            onValidity={setValidity}
            transport={transport}
            onTransport={(value) => setTransport(value as McpTransport | "all")}
            t={t}
          />
          <p className="result-count" aria-live="polite">
            {filtered.length} {t("results")}
          </p>
          {filtered.length === 0 ? (
            <p className="empty-state">{t("noResults")}</p>
          ) : (
            <div className="asset-workspace">
              <VirtualList
                items={filtered}
                selectedKey={selected?.id}
                getKey={(asset) => asset.id}
                label={t("mcpList")}
                onSelect={(asset) => onSelectId(asset.id)}
                renderItem={(asset) => <McpRow asset={asset} t={t} />}
              />
              <McpDetail asset={selected} t={t} />
            </div>
          )}
          <section className="findings-panel">
            <h2>{t("findings")}</h2>
            {(resource.data?.findings.length ?? 0) === 0 ? (
              <p>{t("noFindings")}</p>
            ) : (
              <div className="record-list">
                {resource.data?.findings.map((finding, index) => (
                  <article className="record" key={`${finding.agentId}-${finding.configPath}-${index}`}>
                    <strong>{finding.agentId}</strong>
                    <small>
                      {t(scopeKey(finding.scope))} · {t(validityKey(finding.validity))}
                    </small>
                    <code>{finding.configPath}</code>
                    <p>{finding.detail}</p>
                  </article>
                ))}
              </div>
            )}
          </section>
        </>
      )}
    </section>
  );
}

function McpRow({ asset, t }: { asset: McpAssetDto; t: Translator }) {
  const validity = asset.occurrences[0]?.validity ?? "unknown";
  return (
    <>
      <span className="asset-type asset-type--mcp">M</span>
      <span className="virtual-row__copy">
        <strong>{asset.name}</strong>
        <small>{t(transportKey(asset.transport))}</small>
      </span>
      {asset.hasNameConflict && <span className="conflict">{t("sameNameConflict")}</span>}
      <span className={`validity validity--${validity}`}>{t(validityKey(validity))}</span>
    </>
  );
}

function McpDetail({ asset, t }: { asset?: McpAssetDto; t: Translator }) {
  if (!asset) return <aside className="asset-detail"><p>{t("selectMcp")}</p></aside>;
  return (
    <aside className="asset-detail" aria-live="polite">
      <div className="asset-detail__header">
        <span className="asset-type asset-type--mcp">M</span>
        <div>
          <h2>{asset.name}</h2>
          <p>{t(transportKey(asset.transport))}</p>
        </div>
      </div>
      {asset.hasNameConflict && <p className="conflict-banner">{t("sameNameConflict")}</p>}
      <p className="boundary-note">{t("staticOnly")}</p>
      <div className="facts-grid">
        <Fact label={t("transport")} value={t(transportKey(asset.transport))} />
        <Fact label={t("command")} value={asset.command ?? t("none")} mono />
        <Fact label={t("endpoint")} value={asset.endpoint ?? t("none")} mono />
        <Fact label={t("fingerprint")} value={asset.fingerprint ?? t("none")} mono />
        <Fact
          label={t("environmentNames")}
          value={asset.environmentNames.join(", ") || t("none")}
          mono
        />
        <Fact label={t("headerNames")} value={asset.headerNames.join(", ") || t("none")} mono />
        <Fact
          label={t("arguments")}
          value={`${asset.argumentCount} ${t("argumentsSummary")} ${asset.redactedArgumentCount}`}
        />
      </div>
      <h3>{t("occurrences")}</h3>
      <div className="occurrence-list">
        {asset.occurrences.map((occurrence) => (
          <article className="occurrence-card" key={occurrence.id}>
            <div>
              <span>{t(scopeKey(occurrence.scope))}</span>
              <span className={`validity validity--${occurrence.validity}`}>
                {t(validityKey(occurrence.validity))}
              </span>
            </div>
            <code>{occurrence.configPath}</code>
            <small>{occurrence.validityDetail}</small>
            <small>{t("visibleTo")}: {occurrence.agentIds.join(", ") || t("none")}</small>
          </article>
        ))}
      </div>
    </aside>
  );
}
