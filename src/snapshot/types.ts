export type AgentPresence =
  | "command-available"
  | "installation-found"
  | "config-only"
  | "candidate"
  | "not-found";

export interface DiscoveryEvidenceDto {
  kind: string;
  path: string;
  detail: string;
}

export interface RuntimeInstallationDto {
  path: string;
  selectedByPath: boolean;
  version?: string;
}

export interface AgentRuntimeDto {
  id: string;
  name: string;
  presence: AgentPresence;
  installations: RuntimeInstallationDto[];
  skillCount: number;
  mcpCount: number;
  warningCount: number;
  evidence: DiscoveryEvidenceDto[];
}

export interface ScanSnapshotDto {
  scannedAt: string;
  source: "cached" | "quick-discovery";
  durationMs: number;
  agents: AgentRuntimeDto[];
}
