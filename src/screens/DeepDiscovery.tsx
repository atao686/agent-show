import { useEffect, useMemo, useState } from "react";
import type { MessageKey, Translator } from "../i18n";
import type { SnapshotClient } from "../snapshot/client";
import type {
  DeepDiscoveryPhase,
  DeepDiscoveryProgressDto,
} from "../snapshot/types";
import { SectionTitle } from "./Dashboard";

type DeepStatus = "idle" | "running" | "completed" | "cancelled" | "failed";

const phaseKeys: Record<DeepDiscoveryPhase, MessageKey> = {
  scanning: "deepPhaseScanning",
  consolidating: "deepPhaseConsolidating",
  completed: "deepPhaseCompleted",
  cancelled: "deepPhaseCancelled",
  failed: "deepPhaseFailed",
};

export function DeepDiscovery({
  client,
  onCompleted,
  t,
}: {
  client: SnapshotClient;
  onCompleted: () => Promise<void>;
  t: Translator;
}) {
  const [pathInput, setPathInput] = useState("");
  const [roots, setRoots] = useState<string[]>([]);
  const [status, setStatus] = useState<DeepStatus>("idle");
  const [progress, setProgress] = useState<DeepDiscoveryProgressDto>();
  const [error, setError] = useState(false);
  const [pickerError, setPickerError] = useState(false);
  const [pickerActive, setPickerActive] = useState(false);
  const [commandActive, setCommandActive] = useState(false);
  const running = commandActive;
  const controlsBusy = running || pickerActive;
  const rootKeys = useMemo(() => new Set(roots.map(rootKey)), [roots]);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void client
      .onDeepDiscoveryProgress((next) => {
        if (disposed) return;
        setProgress(next);
        if (next.phase === "completed") setStatus("completed");
        if (next.phase === "cancelled") setStatus("cancelled");
        if (next.phase === "failed") setStatus("failed");
      })
      .then((dispose) => {
        if (disposed) dispose();
        else unlisten = dispose;
      })
      .catch(() => {
        if (!disposed) setError(true);
      });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [client]);

  function addRoot() {
    const root = normalizeDisplayRoot(pathInput);
    if (!root) return;
    if (!rootKeys.has(rootKey(root))) {
      setRoots((current) => [...current, root]);
    }
    setPathInput("");
  }

  async function pickRoots() {
    if (controlsBusy) return;
    setPickerError(false);
    setPickerActive(true);
    try {
      const selected = await client.pickDeepDiscoveryRoots();
      setRoots((current) => mergeRoots(current, selected));
    } catch {
      setPickerError(true);
    } finally {
      setPickerActive(false);
    }
  }

  async function start() {
    if (roots.length === 0 || controlsBusy) return;
    setError(false);
    setProgress({
      roots,
      processedCount: 0,
      candidateCount: 0,
      phase: "scanning",
      finished: false,
      cancelled: false,
    });
    setStatus("running");
    setCommandActive(true);
    try {
      const completion = await client.startDeepDiscovery(roots);
      if (completion === "completed") {
        setStatus("completed");
        await onCompleted();
      } else {
        setStatus("cancelled");
      }
    } catch {
      setStatus("failed");
      setError(true);
    } finally {
      setCommandActive(false);
    }
  }

  async function cancel() {
    if (!running) return;
    try {
      await client.cancelDeepDiscovery();
    } catch {
      setError(true);
    }
  }

  return (
    <section aria-labelledby="deep-discovery-heading">
      <SectionTitle kicker={t("deepDiscovery")} title={t("deepDiscoveryTitle")} />
      <h1 className="visually-hidden" id="deep-discovery-heading">
        {t("deepDiscoveryTitle")}
      </h1>
      <p className="page-subtitle">{t("deepDiscoverySubtitle")}</p>
      <p className="boundary-note">{t("deepDiscoveryBoundary")}</p>

      <div className="deep-workspace">
        <section className="surface-card deep-roots">
          <h2>{t("deepRoots")}</h2>
          <button
            className="directory-picker-button"
            type="button"
            disabled={controlsBusy}
            onClick={() => void pickRoots()}
          >
            {pickerActive ? t("selectingRoots") : t("selectRoots")}
          </button>
          <p className="directory-picker-note">{t("selectRootsHint")}</p>
          <label htmlFor="deep-root-path">{t("deepPathLabel")}</label>
          <span className="deep-path-entry">
            <input
              id="deep-root-path"
              value={pathInput}
              disabled={controlsBusy}
              placeholder={t("deepPathPlaceholder")}
              onChange={(event) => setPathInput(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  addRoot();
                }
              }}
            />
            <button
              type="button"
              disabled={controlsBusy || !pathInput.trim()}
              onClick={addRoot}
            >
              {t("addRoot")}
            </button>
          </span>
          {roots.length === 0 ? (
            <p className="empty-state">{t("noDeepRoots")}</p>
          ) : (
            <div className="record-list" aria-label={t("deepRootList")}>
              {roots.map((root) => (
                <article className="record deep-root-record" key={rootKey(root)}>
                  <code>{root}</code>
                  <button
                    type="button"
                    disabled={controlsBusy}
                    aria-label={`${t("removeRoot")} ${root}`}
                    onClick={() =>
                      setRoots((current) =>
                        current.filter((item) => rootKey(item) !== rootKey(root)),
                      )
                    }
                  >
                    {t("removeRoot")}
                  </button>
                </article>
              ))}
            </div>
          )}
          <p className="deep-confirmation">{t("deepStartConfirmation")}</p>
          <div className="deep-actions">
            <button
              className="refresh-button"
              type="button"
              disabled={roots.length === 0 || controlsBusy}
              onClick={() => void start()}
            >
              {running ? t("deepRunning") : t("startDeepDiscovery")}
            </button>
            <button
              className="danger-button"
              type="button"
              disabled={!running}
              onClick={() => void cancel()}
            >
              {t("cancelDeepDiscovery")}
            </button>
          </div>
          {pickerError && (
            <p className="inline-notice deep-result" role="alert">
              {t("rootPickerFailed")}
            </p>
          )}
        </section>

        <section className="surface-card deep-progress" aria-live="polite">
          <h2>{t("deepProgress")}</h2>
          {progress ? (
            <>
              <p className={`deep-phase deep-phase--${progress.phase}`}>
                {t(phaseKeys[progress.phase])}
              </p>
              <div className="facts-grid">
                <span className="fact">
                  <span>{t("processedCount")}</span>
                  <strong>{progress.processedCount}</strong>
                </span>
                <span className="fact">
                  <span>{t("candidateCount")}</span>
                  <strong>{progress.candidateCount}</strong>
                </span>
              </div>
              <div className="record-list deep-progress-roots">
                {progress.roots.map((root) => (
                  <article className="record" key={rootKey(root)}><code>{root}</code></article>
                ))}
              </div>
            </>
          ) : (
            <p className="empty-state">{t("deepProgressIdle")}</p>
          )}
          {status === "completed" && (
            <p className="inline-notice deep-result">{t("deepCompleted")}</p>
          )}
          {status === "cancelled" && (
            <p className="inline-notice deep-result">{t("deepCancelled")}</p>
          )}
          {(status === "failed" || error) && (
            <p className="inline-notice deep-result" role="alert">
              {t("deepFailed")}
            </p>
          )}
        </section>
      </div>
    </section>
  );
}

function normalizeDisplayRoot(value: string) {
  const trimmed = value.trim().replaceAll("/", "\\");
  if (/^[a-zA-Z]:\\$/.test(trimmed)) return trimmed;
  return trimmed.replace(/\\+$/, "");
}

function rootKey(value: string) {
  return normalizeDisplayRoot(value).toLocaleLowerCase();
}

function mergeRoots(current: string[], selected: string[]) {
  const merged = [...current];
  const keys = new Set(current.map(rootKey));
  for (const candidate of selected) {
    const root = normalizeDisplayRoot(candidate);
    const key = rootKey(root);
    if (root && !keys.has(key)) {
      merged.push(root);
      keys.add(key);
    }
  }
  return merged;
}
