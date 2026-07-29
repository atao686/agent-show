import { invoke } from "@tauri-apps/api/core";
import type {
  CapabilityMatrixDto,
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
  previewSkill(occurrenceId: number): Promise<SkillPreviewDto>;
}

export const tauriSnapshotClient: SnapshotClient = {
  getSnapshot: () => invoke<ScanSnapshotDto>("get_snapshot"),
  runQuickDiscovery: () => invoke<void>("run_quick_discovery"),
  getSkillInventory: () => invoke<SkillInventoryDto>("get_skill_inventory"),
  getMcpInventory: () => invoke<McpInventoryDto>("get_mcp_inventory"),
  getCapabilityMatrix: () =>
    invoke<CapabilityMatrixDto>("get_capability_matrix"),
  previewSkill: (occurrenceId) =>
    invoke<SkillPreviewDto>("preview_skill", { occurrenceId }),
};
