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
  source: "cached" | "quick-discovery" | "deep-discovery";
  durationMs: number;
  agents: AgentRuntimeDto[];
}

export type DeepDiscoveryPhase =
  | "scanning"
  | "consolidating"
  | "completed"
  | "cancelled"
  | "failed";

export interface DeepDiscoveryProgressDto {
  roots: string[];
  processedCount: number;
  candidateCount: number;
  phase: DeepDiscoveryPhase;
  finished: boolean;
  cancelled: boolean;
}

export type DeepDiscoveryCompletion = "completed" | "cancelled";

export type AssetScope = "user" | "project";
export type StaticValidity = "valid" | "warning" | "invalid" | "unknown";

export interface SkillOccurrenceDto {
  id: number;
  sourcePath: string;
  scope: AssetScope;
  projectRoot?: string;
  fingerprint?: string;
  validity: StaticValidity;
  validityDetail: string;
  agentIds: string[];
}

export interface SkillAssetDto {
  id: string;
  name: string;
  description?: string;
  fingerprint?: string;
  hasNameConflict: boolean;
  occurrences: SkillOccurrenceDto[];
}

export interface SkillInventoryDto {
  assets: SkillAssetDto[];
}

export interface SkillPreviewDto {
  occurrenceId: number;
  name: string;
  sourcePath: string;
  fingerprint: string;
  content: string;
}

export type McpTransport =
  | "stdio"
  | "streamable-http"
  | "sse"
  | "unknown";

export interface McpOccurrenceDto {
  id: number;
  configPath: string;
  scope: AssetScope;
  projectRoot?: string;
  validity: StaticValidity;
  validityDetail: string;
  agentIds: string[];
}

export interface McpAssetDto {
  id: string;
  name: string;
  transport: McpTransport;
  command?: string;
  endpoint?: string;
  environmentNames: string[];
  headerNames: string[];
  argumentCount: number;
  redactedArgumentCount: number;
  fingerprint?: string;
  hasNameConflict: boolean;
  occurrences: McpOccurrenceDto[];
}

export interface McpSourceFindingDto {
  agentId: string;
  configPath: string;
  scope: AssetScope;
  projectRoot?: string;
  validity: StaticValidity;
  detail: string;
}

export interface McpInventoryDto {
  assets: McpAssetDto[];
  findings: McpSourceFindingDto[];
}

export type CapabilityRelation =
  | "visible"
  | "compatible"
  | "incompatible"
  | "unknown";

export type CapabilityAssetKind = "skill" | "mcp";

export interface CapabilityOccurrenceRefDto {
  id: number;
  scope: AssetScope;
  projectRoot?: string;
}

export interface CapabilityCellDto {
  agentId: string;
  relation: CapabilityRelation;
  occurrences: CapabilityOccurrenceRefDto[];
  definitionSources: string[];
}

export interface CapabilityRowDto {
  assetId: string;
  assetName: string;
  assetKind: CapabilityAssetKind;
  cells: CapabilityCellDto[];
}

export interface CapabilityMatrixDto {
  agents: Array<{ id: string; name: string }>;
  rows: CapabilityRowDto[];
}
