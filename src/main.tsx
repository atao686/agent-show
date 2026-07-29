import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { devFixtureClient } from "./snapshot/dev-fixture";
import { tauriSnapshotClient } from "./snapshot/client";

const isTauri = "__TAURI_INTERNALS__" in window;
const client = isTauri ? tauriSnapshotClient : devFixtureClient;

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App client={client} />
  </StrictMode>,
);
