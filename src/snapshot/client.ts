import { invoke } from "@tauri-apps/api/core";
import type { ScanSnapshotDto } from "./types";

export interface SnapshotClient {
  getSnapshot(): Promise<ScanSnapshotDto>;
  runQuickDiscovery(): Promise<void>;
}

export const tauriSnapshotClient: SnapshotClient = {
  getSnapshot: () => invoke<ScanSnapshotDto>("get_snapshot"),
  runQuickDiscovery: () => invoke<void>("run_quick_discovery"),
};
