import { useState } from "react";
import type { Translator } from "../i18n";
import type { SnapshotClient } from "../snapshot/client";
import { SectionTitle } from "./Dashboard";

type ClearState = "idle" | "confirming" | "clearing" | "cleared" | "failed";

export function Settings({
  client,
  onCleared,
  t,
}: {
  client: SnapshotClient;
  onCleared: () => Promise<void>;
  t: Translator;
}) {
  const [state, setState] = useState<ClearState>("idle");
  const clearing = state === "clearing";

  async function clear() {
    if (clearing) return;
    setState("clearing");
    try {
      await client.clearCache();
      await onCleared();
      setState("cleared");
    } catch {
      setState("failed");
    }
  }

  return (
    <section aria-labelledby="settings-heading">
      <SectionTitle kicker={t("settings")} title={t("settingsTitle")} />
      <h1 className="visually-hidden" id="settings-heading">
        {t("settingsTitle")}
      </h1>
      <p className="page-subtitle">{t("settingsSubtitle")}</p>

      <section className="surface-card settings-card">
        <h2>{t("clearCache")}</h2>
        <p>{t("clearCacheExplanation")}</p>
        {state === "confirming" ? (
          <div className="cache-confirmation">
            <p className="inline-notice">{t("clearCacheWarning")}</p>
            <div className="deep-actions">
              <button
                type="button"
                disabled={clearing}
                onClick={() => setState("idle")}
              >
                {t("clearCacheCancel")}
              </button>
              <button
                className="danger-button"
                type="button"
                disabled={clearing}
                onClick={() => void clear()}
              >
                {t("clearCacheConfirm")}
              </button>
            </div>
          </div>
        ) : (
          <button
            className="danger-button"
            type="button"
            disabled={clearing}
            onClick={() => setState("confirming")}
          >
            {clearing ? t("clearingCache") : t("clearCache")}
          </button>
        )}
        {state === "cleared" && (
          <p className="inline-notice" role="status">{t("cacheCleared")}</p>
        )}
        {state === "failed" && (
          <p className="inline-notice" role="alert">{t("cacheClearFailed")}</p>
        )}
      </section>
    </section>
  );
}
