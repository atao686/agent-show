import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  CapabilityMatrixDto,
  DeepDiscoveryCompletion,
  DeepDiscoveryProgressDto,
  McpInventoryDto,
  ScanSnapshotDto,
  SkillInventoryDto,
  SkillPreviewDto,
} from "./types";

export interface SnapshotClient {
  getSnapshot(): Promise<ScanSnapshotDto>;
  runQuickDiscovery(): Promise<void>;
  getSkillInventory(): Promise<SkillInventoryDto>;
  getMcpInventory(): Promise<McpInventoryDto>;
  getCapabilityMatrix(): Promise<CapabilityMatrixDto>;
  pickDeepDiscoveryRoots(): Promise<string[]>;
  startDeepDiscovery(roots: string[]): Promise<DeepDiscoveryCompletion>;
  cancelDeepDiscovery(): Promise<boolean>;
  clearCache(): Promise<void>;
  onDeepDiscoveryProgress(
    listener: (progress: DeepDiscoveryProgressDto) => void,
  ): Promise<() => void>;
  previewSkill(occurrenceId: number): Promise<SkillPreviewDto>;
}

export const tauriSnapshotClient: SnapshotClient = {
  getSnapshot: () => invoke<ScanSnapshotDto>("get_snapshot"),
  runQuickDiscovery: () => invoke<void>("run_quick_discovery"),
  getSkillInventory: () => invoke<SkillInventoryDto>("get_skill_inventory"),
  getMcpInventory: () => invoke<McpInventoryDto>("get_mcp_inventory"),
  getCapabilityMatrix: () =>
    invoke<CapabilityMatrixDto>("get_capability_matrix"),
  pickDeepDiscoveryRoots: () =>
    invoke<string[]>("pick_deep_discovery_roots"),
  startDeepDiscovery: (roots) =>
    invoke<DeepDiscoveryCompletion>("start_deep_discovery", { roots }),
  cancelDeepDiscovery: () => invoke<boolean>("cancel_deep_discovery"),
  clearCache: () => invoke<void>("clear_cache"),
  onDeepDiscoveryProgress: async (listener) =>
    listen<DeepDiscoveryProgressDto>(
      "deep-discovery-progress",
      (event) => listener(event.payload),
    ),
  previewSkill: (occurrenceId) =>
    invoke<SkillPreviewDto>("preview_skill", { occurrenceId }),
};
