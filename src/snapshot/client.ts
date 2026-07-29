import { invoke } from "@tauri-apps/api/core";
import type {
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
  previewSkill(occurrenceId: number): Promise<SkillPreviewDto>;
}

export const tauriSnapshotClient: SnapshotClient = {
  getSnapshot: () => invoke<ScanSnapshotDto>("get_snapshot"),
  runQuickDiscovery: () => invoke<void>("run_quick_discovery"),
  getSkillInventory: () => invoke<SkillInventoryDto>("get_skill_inventory"),
  getMcpInventory: () => invoke<McpInventoryDto>("get_mcp_inventory"),
  previewSkill: (occurrenceId) =>
    invoke<SkillPreviewDto>("preview_skill", { occurrenceId }),
};
