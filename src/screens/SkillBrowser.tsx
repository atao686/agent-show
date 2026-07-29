import { useEffect, useMemo, useState } from "react";
import { VirtualList } from "../components/VirtualList";
import type { Translator } from "../i18n";
import { scopeKey, validityKey } from "../i18n";
import type { ResourceState } from "../inventory/useInventory";
import type { SnapshotClient } from "../snapshot/client";
import type {
  AssetScope,
  SkillAssetDto,
  SkillInventoryDto,
  SkillPreviewDto,
  StaticValidity,
} from "../snapshot/types";

export function SkillBrowser({
  resource,
  selectedId,
  onSelectId,
  client,
  t,
}: {
  resource: ResourceState<SkillInventoryDto>;
  selectedId?: string;
  onSelectId: (id: string) => void;
  client: SnapshotClient;
  t: Translator;
}) {
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<AssetScope | "all">("all");
  const [validity, setValidity] = useState<StaticValidity | "all">("all");
  const [preview, setPreview] = useState<SkillPreviewDto>();
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewError, setPreviewError] = useState<string>();
  const assets = resource.data?.assets ?? [];
  const filtered = useMemo(
    () =>
      assets.filter((asset) => {
        const matchesQuery = `${asset.name} ${asset.description ?? ""}`
          .toLowerCase()
          .includes(query.trim().toLowerCase());
        const matchesScope =
          scope === "all" ||
          asset.occurrences.some((occurrence) => occurrence.scope === scope);
        const matchesValidity =
          validity === "all" ||
          asset.occurrences.some((occurrence) => occurrence.validity === validity);
        return matchesQuery && matchesScope && matchesValidity;
      }),
    [assets, query, scope, validity],
  );
  const selected = filtered.find((asset) => asset.id === selectedId) ?? filtered[0];

  useEffect(() => {
    if (selected && selected.id !== selectedId) onSelectId(selected.id);
  }, [onSelectId, selected, selectedId]);

  async function openPreview(occurrenceId: number) {
    setPreview(undefined);
    setPreviewError(undefined);
    setPreviewLoading(true);
    try {
      setPreview(await client.previewSkill(occurrenceId));
    } catch (reason) {
      setPreviewError(typeof reason === "string" ? reason : t("previewFailed"));
    } finally {
      setPreviewLoading(false);
    }
  }

  return (
    <section aria-labelledby="skills-heading">
      <PageHeader
        kicker={t("skillInventory")}
        title={t("localSkills")}
        subtitle={t("skillsSubtitle")}
        headingId="skills-heading"
      />
      {resource.error && !resource.data ? (
        <p role="alert" className="empty-state">{t("loadSkillsFailed")}</p>
      ) : resource.loading && !resource.data ? (
        <p className="empty-state">{t("loadingSkills")}</p>
      ) : assets.length === 0 ? (
        <p className="empty-state">{t("noSkills")}</p>
      ) : (
        <>
          {resource.error && (
            <p role="status" className="inline-notice">{t("loadSkillsFailed")}</p>
          )}
          <AssetToolbar
            query={query}
            onQuery={setQuery}
            searchLabel={t("searchSkills")}
            scope={scope}
            onScope={setScope}
            validity={validity}
            onValidity={setValidity}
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
                label={t("skillList")}
                onSelect={(asset) => {
                  onSelectId(asset.id);
                  setPreview(undefined);
                  setPreviewError(undefined);
                }}
                renderItem={(asset) => <SkillRow asset={asset} t={t} />}
              />
              <SkillDetail
                asset={selected}
                preview={preview}
                previewError={previewError}
                previewLoading={previewLoading}
                onPreview={(id) => void openPreview(id)}
                t={t}
              />
            </div>
          )}
        </>
      )}
    </section>
  );
}

function SkillRow({ asset, t }: { asset: SkillAssetDto; t: Translator }) {
  const worst = worstValidity(asset.occurrences.map((item) => item.validity));
  return (
    <>
      <span className="asset-type asset-type--skill">S</span>
      <span className="virtual-row__copy">
        <strong>{asset.name}</strong>
        <small>{asset.description ?? t("descriptionMissing")}</small>
      </span>
      {asset.hasNameConflict && <span className="conflict">{t("sameNameConflict")}</span>}
      <span className={`validity validity--${worst}`}>{t(validityKey(worst))}</span>
    </>
  );
}

function SkillDetail({
  asset,
  preview,
  previewError,
  previewLoading,
  onPreview,
  t,
}: {
  asset?: SkillAssetDto;
  preview?: SkillPreviewDto;
  previewError?: string;
  previewLoading: boolean;
  onPreview: (id: number) => void;
  t: Translator;
}) {
  if (!asset) return <aside className="asset-detail"><p>{t("selectSkill")}</p></aside>;
  return (
    <aside className="asset-detail" aria-live="polite">
      <div className="asset-detail__header">
        <span className="asset-type asset-type--skill">S</span>
        <div>
          <h2>{asset.name}</h2>
          <p>{asset.description ?? t("descriptionMissing")}</p>
        </div>
      </div>
      {asset.hasNameConflict && <p className="conflict-banner">{t("sameNameConflict")}</p>}
      <Fact label={t("fingerprint")} value={asset.fingerprint ?? t("none")} mono />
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
            <code>{occurrence.sourcePath}</code>
            <small>{occurrence.validityDetail}</small>
            <small>{t("visibleTo")}: {occurrence.agentIds.join(", ") || t("none")}</small>
            <button type="button" onClick={() => onPreview(occurrence.id)}>
              {t("previewSkill")}
            </button>
          </article>
        ))}
      </div>
      <div className="preview-box">
        {previewLoading ? (
          <p>{t("previewLoading")}</p>
        ) : previewError ? (
          <p role="alert">{previewError}</p>
        ) : preview ? (
          <>
            <strong>{preview.name}</strong>
            <code>{preview.sourcePath}</code>
            <pre>{preview.content}</pre>
          </>
        ) : (
          <p>{t("previewEmpty")}</p>
        )}
      </div>
    </aside>
  );
}

export function PageHeader({
  kicker,
  title,
  subtitle,
  headingId,
}: {
  kicker: string;
  title: string;
  subtitle: string;
  headingId: string;
}) {
  return (
    <header className="page-header">
      <div>
        <p className="eyebrow">{kicker}</p>
        <h1 id={headingId}>{title}</h1>
        <p>{subtitle}</p>
      </div>
    </header>
  );
}

export function AssetToolbar({
  query,
  onQuery,
  searchLabel,
  scope,
  onScope,
  validity,
  onValidity,
  t,
  transport,
  onTransport,
}: {
  query: string;
  onQuery: (value: string) => void;
  searchLabel: string;
  scope: AssetScope | "all";
  onScope: (value: AssetScope | "all") => void;
  validity: StaticValidity | "all";
  onValidity: (value: StaticValidity | "all") => void;
  t: Translator;
  transport?: string;
  onTransport?: (value: string) => void;
}) {
  return (
    <div className="asset-toolbar">
      <label className="search-field">
        <span>{searchLabel}</span>
        <input
          type="search"
          value={query}
          onChange={(event) => onQuery(event.target.value)}
        />
      </label>
      <label>
        <span>{t("scope")}</span>
        <select value={scope} onChange={(event) => onScope(event.target.value as AssetScope | "all")}>
          <option value="all">{t("allScopes")}</option>
          <option value="user">{t("userScope")}</option>
          <option value="project">{t("projectScope")}</option>
        </select>
      </label>
      <label>
        <span>{t("validity")}</span>
        <select
          value={validity}
          onChange={(event) => onValidity(event.target.value as StaticValidity | "all")}
        >
          <option value="all">{t("allValidity")}</option>
          <option value="valid">{t("valid")}</option>
          <option value="warning">{t("warning")}</option>
          <option value="invalid">{t("invalid")}</option>
          <option value="unknown">{t("unknown")}</option>
        </select>
      </label>
      {onTransport && (
        <label>
          <span>{t("transport")}</span>
          <select value={transport} onChange={(event) => onTransport(event.target.value)}>
            <option value="all">{t("allTransports")}</option>
            <option value="stdio">{t("stdio")}</option>
            <option value="streamable-http">{t("streamableHttp")}</option>
            <option value="sse">{t("sse")}</option>
            <option value="unknown">{t("unknownTransport")}</option>
          </select>
        </label>
      )}
    </div>
  );
}

export function Fact({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="fact">
      <span>{label}</span>
      {mono ? <code>{value}</code> : <strong>{value}</strong>}
    </div>
  );
}

function worstValidity(values: StaticValidity[]): StaticValidity {
  const order: StaticValidity[] = ["invalid", "warning", "unknown", "valid"];
  return order.find((value) => values.includes(value)) ?? "unknown";
}
