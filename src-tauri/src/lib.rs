//! Agent Show native core.
//!
//! The core owns discovery conclusions and persisted, frontend-safe snapshots.
//! Platform evidence sources feed this boundary; they never execute an Agent.

pub mod deep;
mod desktop;
pub mod mcp;
pub mod skills;
pub mod windows;

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    time::Instant,
};

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::deep::{
    CancellationToken, DeepDiscoveryError, DeepDiscoveryPhase, DeepDiscoveryProgress,
    DeepScanController, DeepScanLifecycleError, traverse_deep_roots,
};
use crate::mcp::{
    McpConfigCacheEntry, McpDiscoveryEnvironment, McpDiscoveryResult, McpOccurrence,
    McpSourceFinding, McpTransport, discover_mcp_occurrences_incremental,
};
use crate::skills::{
    AssetScope, SkillDiscoveryEnvironment, SkillManifestCacheEntry, SkillOccurrence,
    SkillPreviewError, StaticValidity, discover_skill_occurrences_incremental, read_skill_preview,
};
use crate::windows::{
    PackageRecordCacheEntry, WindowsEnvironment, discover_windows_evidence_incremental,
};

pub use desktop::run_desktop;

const BUILT_IN_AGENT_DEFINITIONS: &str = include_str!("../definitions/agents.json");

#[derive(Debug, Error)]
pub enum AgentShowError {
    #[error("snapshot database error")]
    Database(#[from] rusqlite::Error),
    #[error("built-in Agent Definition Catalog is invalid")]
    DefinitionCatalog(#[from] DefinitionCatalogError),
    #[error("scan timestamp could not be formatted")]
    Timestamp(#[from] time::error::Format),
    #[error("Skill occurrence 不存在")]
    SkillOccurrenceNotFound,
    #[error(transparent)]
    SkillPreview(#[from] SkillPreviewError),
    #[error(transparent)]
    DeepDiscovery(#[from] DeepDiscoveryError),
    #[error(transparent)]
    DeepScanLifecycle(#[from] DeepScanLifecycleError),
}

#[derive(Debug, Error)]
pub enum DefinitionCatalogError {
    #[error("catalog JSON does not match the versioned structure")]
    InvalidJson(#[source] serde_json::Error),
    #[error("catalog schemaVersion must be 1")]
    UnsupportedSchemaVersion,
    #[error("catalog agents must contain at least one definition")]
    EmptyCatalog,
    #[error("agent definition {index} has an invalid id")]
    InvalidAgentId { index: usize },
    #[error("agent definition {index} duplicates an earlier id")]
    DuplicateAgentId { index: usize },
    #[error("agent definition {index} has an invalid name")]
    InvalidAgentName { index: usize },
    #[error("agent definition {index} must declare at least one command candidate")]
    MissingCommandCandidate { index: usize },
    #[error("agent definition {index} has an invalid command candidate at index {candidate}")]
    InvalidCommandCandidate { index: usize, candidate: usize },
    #[error("agent definition {index} has an invalid configEvidence path at index {path}")]
    InvalidConfigEvidencePath { index: usize, path: usize },
    #[error("agent definition {index} has an invalid {field} asset path at index {path}")]
    InvalidAssetPath {
        index: usize,
        field: &'static str,
        path: usize,
    },
    #[error("agent definition {index} has an invalid package name at index {package}")]
    InvalidPackageName { index: usize, package: usize },
    #[error("agent definition {index} must cite an HTTPS compatibility source")]
    MissingCompatibilitySource { index: usize },
    #[error("agent definition {index} has an invalid compatibility source at index {source_index}")]
    InvalidCompatibilitySource { index: usize, source_index: usize },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentDefinitionCatalog {
    schema_version: u32,
    agents: Vec<AgentDefinition>,
}

impl AgentDefinitionCatalog {
    pub fn built_in() -> Result<Self, AgentShowError> {
        Ok(Self::from_json(BUILT_IN_AGENT_DEFINITIONS)?)
    }

    pub fn from_json(source: &str) -> Result<Self, DefinitionCatalogError> {
        let catalog: Self =
            serde_json::from_str(source).map_err(DefinitionCatalogError::InvalidJson)?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn agents(&self) -> &[AgentDefinition] {
        &self.agents
    }

    fn validate(&self) -> Result<(), DefinitionCatalogError> {
        if self.schema_version != 1 {
            return Err(DefinitionCatalogError::UnsupportedSchemaVersion);
        }
        if self.agents.is_empty() {
            return Err(DefinitionCatalogError::EmptyCatalog);
        }

        let mut ids = BTreeSet::new();
        for (index, agent) in self.agents.iter().enumerate() {
            if !is_valid_agent_id(&agent.id) {
                return Err(DefinitionCatalogError::InvalidAgentId { index });
            }
            if !ids.insert(agent.id.as_str()) {
                return Err(DefinitionCatalogError::DuplicateAgentId { index });
            }
            if agent.name.trim().is_empty() || agent.name.chars().any(char::is_control) {
                return Err(DefinitionCatalogError::InvalidAgentName { index });
            }
            if agent.command_candidates.is_empty() {
                return Err(DefinitionCatalogError::MissingCommandCandidate { index });
            }
            for (candidate, command) in agent.command_candidates.iter().enumerate() {
                if !is_valid_command_candidate(command) {
                    return Err(DefinitionCatalogError::InvalidCommandCandidate {
                        index,
                        candidate,
                    });
                }
            }
            for (path, configured_path) in agent.config_evidence.iter().enumerate() {
                if !is_valid_user_definition_path(configured_path) {
                    return Err(DefinitionCatalogError::InvalidConfigEvidencePath { index, path });
                }
            }
            validate_asset_paths(index, "skillLocations", &agent.skill_locations)?;
            validate_asset_paths(index, "mcpConfigLocations", &agent.mcp_config_locations)?;

            for (package, package_name) in agent.package_names.iter().enumerate() {
                if package_name.trim().is_empty()
                    || package_name.chars().any(char::is_control)
                    || package_name.chars().any(char::is_whitespace)
                {
                    return Err(DefinitionCatalogError::InvalidPackageName { index, package });
                }
            }

            let compatibility_is_declared = agent.compatibility.skill_md.is_some()
                || agent.compatibility.mcp_transports.stdio.is_some()
                || agent.compatibility.mcp_transports.streamable_http.is_some()
                || agent.compatibility.mcp_transports.sse.is_some();
            if compatibility_is_declared && agent.compatibility.sources.is_empty() {
                return Err(DefinitionCatalogError::MissingCompatibilitySource { index });
            }
            for (source_index, reference) in agent.compatibility.sources.iter().enumerate() {
                if !is_safe_compatibility_source(reference) {
                    return Err(DefinitionCatalogError::InvalidCompatibilitySource {
                        index,
                        source_index,
                    });
                }
            }
        }
        Ok(())
    }
}

fn is_valid_agent_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_lowercase()
        && bytes[bytes.len() - 1].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
        && !id.contains("--")
}

fn is_valid_command_candidate(candidate: &str) -> bool {
    !candidate.is_empty()
        && candidate != "."
        && candidate != ".."
        && candidate
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn validate_asset_paths(
    index: usize,
    field: &'static str,
    locations: &[AssetLocationDefinition],
) -> Result<(), DefinitionCatalogError> {
    for (path, location) in locations.iter().enumerate() {
        let valid = match location.scope {
            AssetScopeDefinition::User => is_valid_user_definition_path(&location.path),
            AssetScopeDefinition::Project => is_valid_project_definition_path(&location.path),
        };
        if !valid {
            return Err(DefinitionCatalogError::InvalidAssetPath { index, field, path });
        }
    }
    Ok(())
}

fn has_safe_path_segments(path: &str) -> bool {
    !path.is_empty()
        && !path.chars().any(char::is_control)
        && !path.contains(['*', '?'])
        && path
            .split(['/', '\\'])
            .all(|segment| !matches!(segment, "" | "." | ".."))
}

fn is_valid_user_definition_path(path: &str) -> bool {
    const ROOTS: [&str; 3] = ["%USERPROFILE%", "%APPDATA%", "%LOCALAPPDATA%"];
    ROOTS.iter().any(|root| {
        path.strip_prefix(root)
            .and_then(|suffix| suffix.strip_prefix(['/', '\\']))
            .is_some_and(has_safe_path_segments)
    })
}

fn is_valid_project_definition_path(path: &str) -> bool {
    !path.starts_with(['/', '\\'])
        && !path.contains('%')
        && !path.contains(':')
        && has_safe_path_segments(path)
}

fn is_safe_compatibility_source(source: &str) -> bool {
    url::Url::parse(source).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentDefinition {
    pub id: String,
    pub name: String,
    command_candidates: Vec<String>,
    config_evidence: Vec<String>,
    #[serde(default)]
    package_names: Vec<String>,
    #[allow(dead_code)]
    skill_locations: Vec<AssetLocationDefinition>,
    #[allow(dead_code)]
    mcp_config_locations: Vec<AssetLocationDefinition>,
    #[serde(default)]
    compatibility: CompatibilityDefinition,
}

impl AgentDefinition {
    pub fn skill_md_support(&self) -> Option<CompatibilitySupport> {
        self.compatibility.skill_md
    }

    pub fn mcp_transport_support(&self, transport: McpTransport) -> Option<CompatibilitySupport> {
        match transport {
            McpTransport::Stdio => self.compatibility.mcp_transports.stdio,
            McpTransport::StreamableHttp => self.compatibility.mcp_transports.streamable_http,
            McpTransport::Sse => self.compatibility.mcp_transports.sse,
            McpTransport::Unknown => None,
        }
    }

    pub fn compatibility_sources(&self) -> &[String] {
        &self.compatibility.sources
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CompatibilityDefinition {
    skill_md: Option<CompatibilitySupport>,
    #[serde(default)]
    mcp_transports: McpTransportCompatibilityDefinition,
    #[serde(default)]
    sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct McpTransportCompatibilityDefinition {
    stdio: Option<CompatibilitySupport>,
    streamable_http: Option<CompatibilitySupport>,
    sse: Option<CompatibilitySupport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompatibilitySupport {
    Supported,
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AssetLocationDefinition {
    #[allow(dead_code)]
    scope: AssetScopeDefinition,
    #[allow(dead_code)]
    path: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum AssetScopeDefinition {
    User,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceKind {
    PathCommand,
    InstallationRecord,
    ConfigDirectory,
    CandidatePath,
}

impl EvidenceKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::PathCommand => "path-command",
            Self::InstallationRecord => "installation-record",
            Self::ConfigDirectory => "config-directory",
            Self::CandidatePath => "candidate-path",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryEvidence {
    pub agent_id: String,
    pub kind: EvidenceKind,
    pub path: String,
    pub detail: String,
    pub selected_by_path: bool,
    pub version: Option<String>,
}

impl DiscoveryEvidence {
    pub fn new(
        agent_id: impl Into<String>,
        kind: EvidenceKind,
        path: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        let selected_by_path = kind == EvidenceKind::PathCommand;
        Self {
            agent_id: agent_id.into(),
            kind,
            path: path.into(),
            detail: detail.into(),
            selected_by_path,
            version: None,
        }
    }

    pub fn with_selected_by_path(mut self, selected_by_path: bool) -> Self {
        self.selected_by_path = selected_by_path;
        self
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}

pub type DiscoveryEvidenceFixture = DiscoveryEvidence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentPresence {
    CommandAvailable,
    InstallationFound,
    ConfigOnly,
    Candidate,
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryEvidenceDto {
    pub kind: String,
    pub path: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInstallationDto {
    pub path: String,
    pub selected_by_path: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRuntimeDto {
    pub id: String,
    pub name: String,
    pub presence: AgentPresence,
    pub installations: Vec<RuntimeInstallationDto>,
    pub skill_count: u32,
    pub mcp_count: u32,
    pub warning_count: u32,
    pub evidence: Vec<DiscoveryEvidenceDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSnapshotDto {
    pub scanned_at: String,
    pub source: String,
    pub duration_ms: u64,
    pub agents: Vec<AgentRuntimeDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInventoryDto {
    pub assets: Vec<SkillAssetDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillAssetDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub fingerprint: Option<String>,
    pub has_name_conflict: bool,
    pub occurrences: Vec<SkillOccurrenceDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillOccurrenceDto {
    pub id: i64,
    pub source_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub fingerprint: Option<String>,
    pub validity: StaticValidity,
    pub validity_detail: String,
    pub agent_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillPreviewDto {
    pub occurrence_id: i64,
    pub name: String,
    pub source_path: String,
    pub fingerprint: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpInventoryDto {
    pub assets: Vec<McpAssetDto>,
    pub findings: Vec<McpSourceFindingDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpAssetDto {
    pub id: String,
    pub name: String,
    pub transport: McpTransport,
    pub command: Option<String>,
    pub endpoint: Option<String>,
    pub environment_names: Vec<String>,
    pub header_names: Vec<String>,
    pub argument_count: u32,
    pub redacted_argument_count: u32,
    pub fingerprint: Option<String>,
    pub has_name_conflict: bool,
    pub occurrences: Vec<McpOccurrenceDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpOccurrenceDto {
    pub id: i64,
    pub config_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub validity: StaticValidity,
    pub validity_detail: String,
    pub agent_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpSourceFindingDto {
    pub agent_id: String,
    pub config_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub validity: StaticValidity,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CapabilityRelation {
    Visible,
    Compatible,
    Incompatible,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CapabilityAssetKind {
    Skill,
    Mcp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityOccurrenceRefDto {
    pub id: i64,
    pub scope: AssetScope,
    pub project_root: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityCellDto {
    pub agent_id: String,
    pub relation: CapabilityRelation,
    pub occurrences: Vec<CapabilityOccurrenceRefDto>,
    pub definition_sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityRowDto {
    pub asset_id: String,
    pub asset_name: String,
    pub asset_kind: CapabilityAssetKind,
    pub cells: Vec<CapabilityCellDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityMatrixDto {
    pub agents: Vec<CapabilityAgentDto>,
    pub rows: Vec<CapabilityRowDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityAgentDto {
    pub id: String,
    pub name: String,
}

pub fn build_capability_matrix(
    catalog: &AgentDefinitionCatalog,
    skills: &SkillInventoryDto,
    mcp: &McpInventoryDto,
) -> CapabilityMatrixDto {
    let agents = catalog
        .agents()
        .iter()
        .map(|agent| CapabilityAgentDto {
            id: agent.id.clone(),
            name: agent.name.clone(),
        })
        .collect();
    let mut rows = Vec::with_capacity(skills.assets.len() + mcp.assets.len());

    for asset in &skills.assets {
        rows.push(CapabilityRowDto {
            asset_id: asset.id.clone(),
            asset_name: asset.name.clone(),
            asset_kind: CapabilityAssetKind::Skill,
            cells: catalog
                .agents()
                .iter()
                .map(|agent| {
                    let occurrences = asset
                        .occurrences
                        .iter()
                        .filter(|occurrence| occurrence.agent_ids.contains(&agent.id))
                        .map(|occurrence| CapabilityOccurrenceRefDto {
                            id: occurrence.id,
                            scope: occurrence.scope,
                            project_root: occurrence.project_root.clone(),
                        })
                        .collect::<Vec<_>>();
                    capability_cell(agent, occurrences, agent.skill_md_support())
                })
                .collect(),
        });
    }

    for asset in &mcp.assets {
        rows.push(CapabilityRowDto {
            asset_id: asset.id.clone(),
            asset_name: asset.name.clone(),
            asset_kind: CapabilityAssetKind::Mcp,
            cells: catalog
                .agents()
                .iter()
                .map(|agent| {
                    let occurrences = asset
                        .occurrences
                        .iter()
                        .filter(|occurrence| occurrence.agent_ids.contains(&agent.id))
                        .map(|occurrence| CapabilityOccurrenceRefDto {
                            id: occurrence.id,
                            scope: occurrence.scope,
                            project_root: occurrence.project_root.clone(),
                        })
                        .collect::<Vec<_>>();
                    capability_cell(
                        agent,
                        occurrences,
                        agent.mcp_transport_support(asset.transport),
                    )
                })
                .collect(),
        });
    }

    rows.sort_by(|left, right| {
        left.asset_name
            .to_lowercase()
            .cmp(&right.asset_name.to_lowercase())
            .then_with(|| left.asset_id.cmp(&right.asset_id))
    });
    CapabilityMatrixDto { agents, rows }
}

fn capability_cell(
    agent: &AgentDefinition,
    occurrences: Vec<CapabilityOccurrenceRefDto>,
    support: Option<CompatibilitySupport>,
) -> CapabilityCellDto {
    let relation = if !occurrences.is_empty() {
        CapabilityRelation::Visible
    } else {
        match support {
            Some(CompatibilitySupport::Supported) => CapabilityRelation::Compatible,
            Some(CompatibilitySupport::Unsupported) => CapabilityRelation::Incompatible,
            None => CapabilityRelation::Unknown,
        }
    };
    CapabilityCellDto {
        agent_id: agent.id.clone(),
        relation,
        occurrences,
        definition_sources: if relation == CapabilityRelation::Visible {
            Vec::new()
        } else {
            agent.compatibility_sources().to_vec()
        },
    }
}

pub struct SnapshotRepository {
    database_path: PathBuf,
}

impl SnapshotRepository {
    pub fn open(database_path: impl AsRef<Path>) -> Result<Self, AgentShowError> {
        let repository = Self {
            database_path: database_path.as_ref().to_owned(),
        };
        let connection = Connection::open(&repository.database_path)?;
        migrate(&connection)?;
        Ok(repository)
    }

    pub fn get_snapshot(&self) -> Result<ScanSnapshotDto, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;

        let (scanned_at, source, duration_ms) = connection.query_row(
            "SELECT scanned_at, source, duration_ms FROM scan_metadata WHERE id = 1",
            [],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, u64>(2)?,
                ))
            },
        )?;

        let mut agent_statement = connection.prepare(
            "SELECT id, name, presence, skill_count, mcp_count, warning_count
             FROM agent_runtimes
             ORDER BY ordinal",
        )?;
        let agents = agent_statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    parse_presence(&row.get::<_, String>(2)?),
                    row.get::<_, u32>(3)?,
                    row.get::<_, u32>(4)?,
                    row.get::<_, u32>(5)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(
                |(id, name, presence, skill_count, mcp_count, warning_count)| {
                    let installations = query_installations(&connection, &id)?;
                    let evidence = query_evidence(&connection, &id)?;
                    Ok(AgentRuntimeDto {
                        id,
                        name,
                        presence,
                        installations,
                        skill_count,
                        mcp_count,
                        warning_count,
                        evidence,
                    })
                },
            )
            .collect::<Result<Vec<_>, rusqlite::Error>>()?;

        Ok(ScanSnapshotDto {
            scanned_at,
            source,
            duration_ms,
            agents,
        })
    }

    pub fn clear_cache(&self) -> Result<(), AgentShowError> {
        let catalog = AgentDefinitionCatalog::built_in()?;
        let scanned_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
        let mut connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let transaction = connection.transaction()?;

        transaction.execute("DELETE FROM skill_visibility", [])?;
        transaction.execute("DELETE FROM skill_name_conflicts", [])?;
        transaction.execute("DELETE FROM skill_occurrences", [])?;
        transaction.execute("DELETE FROM skill_assets", [])?;
        transaction.execute("DELETE FROM mcp_visibility", [])?;
        transaction.execute("DELETE FROM mcp_name_conflicts", [])?;
        transaction.execute("DELETE FROM mcp_occurrences", [])?;
        transaction.execute("DELETE FROM mcp_assets", [])?;
        transaction.execute("DELETE FROM mcp_source_findings", [])?;
        transaction.execute("DELETE FROM runtime_installations", [])?;
        transaction.execute("DELETE FROM discovery_evidence", [])?;
        transaction.execute("DELETE FROM agent_runtimes", [])?;
        transaction.execute("DELETE FROM discovery_file_cache", [])?;
        transaction.execute("DELETE FROM skill_file_cache", [])?;
        transaction.execute("DELETE FROM mcp_config_cache", [])?;
        transaction.execute("DELETE FROM scan_metadata", [])?;

        transaction.execute(
            "INSERT INTO scan_metadata (id, scanned_at, source, duration_ms)
             VALUES (1, ?1, 'cached', 0)",
            params![scanned_at],
        )?;
        for (ordinal, definition) in catalog.agents().iter().enumerate() {
            transaction.execute(
                "INSERT INTO agent_runtimes
                   (id, name, presence, ordinal, skill_count, mcp_count, warning_count)
                 VALUES (?1, ?2, 'not-found', ?3, 0, 0, 0)",
                params![
                    definition.id,
                    definition.name,
                    i64::try_from(ordinal).unwrap_or(i64::MAX)
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn get_skill_inventory(&self) -> Result<SkillInventoryDto, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let mut statement = connection.prepare(
            "SELECT id, name, description, fingerprint,
                    EXISTS(SELECT 1 FROM skill_name_conflicts c WHERE c.asset_id = a.id)
             FROM skill_assets a
             ORDER BY lower(name), id",
        )?;
        let assets = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, bool>(4)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|(id, name, description, fingerprint, has_name_conflict)| {
                Ok(SkillAssetDto {
                    occurrences: query_skill_occurrences(&connection, &id)?,
                    id,
                    name,
                    description,
                    fingerprint,
                    has_name_conflict,
                })
            })
            .collect::<Result<Vec<_>, rusqlite::Error>>()?;
        Ok(SkillInventoryDto { assets })
    }

    pub fn get_mcp_inventory(&self) -> Result<McpInventoryDto, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let mut statement = connection.prepare(
            "SELECT id, name, transport, command, endpoint, environment_names_json,
                    header_names_json, argument_count, redacted_argument_count, fingerprint,
                    EXISTS(SELECT 1 FROM mcp_name_conflicts c WHERE c.asset_id = a.id)
             FROM mcp_assets a
             ORDER BY lower(name), id",
        )?;
        let assets = statement
            .query_map([], |row| {
                let environment_names_json = row.get::<_, String>(5)?;
                let header_names_json = row.get::<_, String>(6)?;
                Ok(McpAssetDto {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    transport: parse_mcp_transport(&row.get::<_, String>(2)?),
                    command: row.get(3)?,
                    endpoint: row.get(4)?,
                    environment_names: serde_json::from_str(&environment_names_json)
                        .unwrap_or_default(),
                    header_names: serde_json::from_str(&header_names_json).unwrap_or_default(),
                    argument_count: row.get(7)?,
                    redacted_argument_count: row.get(8)?,
                    fingerprint: row.get(9)?,
                    has_name_conflict: row.get(10)?,
                    occurrences: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|mut asset| {
                asset.occurrences = query_mcp_occurrences(&connection, &asset.id)?;
                Ok(asset)
            })
            .collect::<Result<Vec<_>, rusqlite::Error>>()?;
        let mut finding_statement = connection.prepare(
            "SELECT agent_id, config_path, scope, project_root, validity, detail
             FROM mcp_source_findings
             ORDER BY agent_id, lower(config_path), project_root",
        )?;
        let findings = finding_statement
            .query_map([], |row| {
                Ok(McpSourceFindingDto {
                    agent_id: row.get(0)?,
                    config_path: row.get(1)?,
                    scope: parse_asset_scope(&row.get::<_, String>(2)?),
                    project_root: row.get(3)?,
                    validity: parse_static_validity(&row.get::<_, String>(4)?),
                    detail: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(McpInventoryDto { assets, findings })
    }

    pub fn get_capability_matrix(&self) -> Result<CapabilityMatrixDto, AgentShowError> {
        let catalog = AgentDefinitionCatalog::built_in()?;
        let skills = self.get_skill_inventory()?;
        let mcp = self.get_mcp_inventory()?;
        Ok(build_capability_matrix(&catalog, &skills, &mcp))
    }

    pub fn preview_skill(&self, occurrence_id: i64) -> Result<SkillPreviewDto, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let result = connection.query_row(
            "SELECT a.name, o.source_path, o.manifest_path, o.fingerprint
             FROM skill_occurrences o
             JOIN skill_assets a ON a.id = o.asset_id
             WHERE o.id = ?1",
            [occurrence_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        );
        let (name, source_path, manifest_path, fingerprint) = match result {
            Ok(value) => value,
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                return Err(AgentShowError::SkillOccurrenceNotFound);
            }
            Err(error) => return Err(error.into()),
        };
        let content = read_skill_preview(
            Path::new(&source_path),
            Path::new(&manifest_path),
            fingerprint.as_deref(),
        )?;
        let fingerprint = fingerprint.ok_or(SkillPreviewError::Stale)?;
        Ok(SkillPreviewDto {
            occurrence_id,
            name,
            source_path,
            fingerprint,
            content,
        })
    }

    fn package_record_cache(&self) -> Result<Vec<PackageRecordCacheEntry>, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let mut statement = connection.prepare(
            "SELECT path, size_bytes, modified_unix_ms, package_name, version
             FROM discovery_file_cache
             ORDER BY path",
        )?;
        Ok(statement
            .query_map([], |row| {
                Ok(PackageRecordCacheEntry {
                    path: row.get(0)?,
                    size_bytes: row.get(1)?,
                    modified_unix_ms: row.get(2)?,
                    package_name: row.get(3)?,
                    version: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?)
    }

    fn skill_manifest_cache(&self) -> Result<Vec<SkillManifestCacheEntry>, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let mut statement = connection.prepare(
            "SELECT manifest_path, size_bytes, modified_unix_ms, name, description,
                    fingerprint, validity, validity_detail
             FROM skill_file_cache
             ORDER BY manifest_path",
        )?;
        Ok(statement
            .query_map([], |row| {
                Ok(SkillManifestCacheEntry {
                    manifest_path: row.get(0)?,
                    size_bytes: row.get(1)?,
                    modified_unix_ms: row.get(2)?,
                    name: row.get(3)?,
                    description: row.get(4)?,
                    fingerprint: row.get(5)?,
                    validity: parse_static_validity(&row.get::<_, String>(6)?),
                    validity_detail: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?)
    }

    fn mcp_config_cache(&self) -> Result<Vec<McpConfigCacheEntry>, AgentShowError> {
        let connection = Connection::open(&self.database_path)?;
        migrate(&connection)?;
        let mut statement = connection.prepare(
            "SELECT agent_id, config_path, scope, project_root, size_bytes, modified_unix_ms,
                    servers_json, finding_validity, finding_detail
             FROM mcp_config_cache
             ORDER BY agent_id, config_path, scope, project_root",
        )?;
        Ok(statement
            .query_map([], |row| {
                let finding_validity = row.get::<_, Option<String>>(7)?;
                Ok(McpConfigCacheEntry {
                    agent_id: row.get(0)?,
                    config_path: row.get(1)?,
                    scope: parse_asset_scope(&row.get::<_, String>(2)?),
                    project_root: {
                        let value = row.get::<_, String>(3)?;
                        (!value.is_empty()).then_some(value)
                    },
                    size_bytes: row.get(4)?,
                    modified_unix_ms: row.get(5)?,
                    servers: serde_json::from_str(&row.get::<_, String>(6)?).unwrap_or_default(),
                    finding: finding_validity.map(|validity| crate::mcp::McpConfigFinding {
                        validity: parse_static_validity(&validity),
                        detail: row
                            .get::<_, Option<String>>(8)
                            .ok()
                            .flatten()
                            .unwrap_or_default(),
                    }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?)
    }
}

pub fn clear_snapshot_cache(
    database_path: impl AsRef<Path>,
    deep_scans: &DeepScanController,
) -> Result<(), AgentShowError> {
    let _exclusive = deep_scans.begin()?;
    let result =
        SnapshotRepository::open(database_path).and_then(|repository| repository.clear_cache());
    deep_scans.finish();
    result
}

pub fn run_fixture_discovery(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    evidence: Vec<DiscoveryEvidenceFixture>,
) -> Result<(), AgentShowError> {
    persist_discovery(
        database_path,
        scanned_at,
        0,
        "quick-discovery",
        DiscoveryPayload {
            evidence,
            ..DiscoveryPayload::default()
        },
    )
}

pub fn run_fixture_discovery_with_skills(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    evidence: Vec<DiscoveryEvidenceFixture>,
    skills: Vec<SkillOccurrence>,
) -> Result<(), AgentShowError> {
    persist_discovery(
        database_path,
        scanned_at,
        0,
        "quick-discovery",
        DiscoveryPayload {
            evidence,
            skills,
            ..DiscoveryPayload::default()
        },
    )
}

pub fn run_fixture_discovery_with_assets(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    evidence: Vec<DiscoveryEvidenceFixture>,
    skills: Vec<SkillOccurrence>,
    mcp: McpDiscoveryResult,
) -> Result<(), AgentShowError> {
    persist_discovery(
        database_path,
        scanned_at,
        0,
        "quick-discovery",
        DiscoveryPayload {
            evidence,
            skills,
            mcp,
            ..DiscoveryPayload::default()
        },
    )
}

pub fn run_windows_quick_discovery(database_path: impl AsRef<Path>) -> Result<(), AgentShowError> {
    let started = Instant::now();
    let repository = SnapshotRepository::open(&database_path)?;
    let cached_package_records = repository.package_record_cache()?;
    let cached_skill_manifests = repository.skill_manifest_cache()?;
    let cached_mcp_configs = repository.mcp_config_cache()?;
    let catalog = AgentDefinitionCatalog::built_in()?;
    let discovery = discover_windows_evidence_incremental(
        &catalog,
        &WindowsEnvironment::current(),
        &cached_package_records,
    );
    let skills = discover_skill_occurrences_incremental(
        &catalog,
        &SkillDiscoveryEnvironment::current_user_only(),
        &cached_skill_manifests,
    );
    let mcp = discover_mcp_occurrences_incremental(
        &catalog,
        &McpDiscoveryEnvironment::current_user_only(),
        &cached_mcp_configs,
    );
    let scanned_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    persist_discovery(
        database_path,
        &scanned_at,
        duration_ms,
        "quick-discovery",
        DiscoveryPayload {
            evidence: discovery.evidence,
            package_records: discovery.package_records,
            skills: skills.occurrences,
            skill_manifest_cache: skills.manifest_cache,
            mcp,
        },
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeepDiscoveryCompletion {
    Completed,
    Cancelled,
}

pub fn run_windows_deep_discovery(
    database_path: impl AsRef<Path>,
    roots: Vec<PathBuf>,
    cancellation: &CancellationToken,
    on_progress: impl FnMut(DeepDiscoveryProgress),
) -> Result<DeepDiscoveryCompletion, AgentShowError> {
    run_deep_discovery_with_environment(
        database_path,
        roots,
        cancellation,
        &DeepDiscoveryEnvironment::current(),
        on_progress,
    )
}

#[derive(Debug, Clone)]
pub struct DeepDiscoveryEnvironment {
    windows: WindowsEnvironment,
    variables: Vec<(String, OsString)>,
}

impl DeepDiscoveryEnvironment {
    pub fn current() -> Self {
        Self {
            windows: WindowsEnvironment::current(),
            variables: env::vars_os()
                .filter_map(|(name, value)| name.into_string().ok().map(|name| (name, value)))
                .collect(),
        }
    }

    pub fn from_parts(
        windows: WindowsEnvironment,
        variables: impl IntoIterator<Item = (String, OsString)>,
    ) -> Self {
        Self {
            windows,
            variables: variables.into_iter().collect(),
        }
    }
}

pub fn run_deep_discovery_with_environment(
    database_path: impl AsRef<Path>,
    roots: Vec<PathBuf>,
    cancellation: &CancellationToken,
    environment: &DeepDiscoveryEnvironment,
    mut on_progress: impl FnMut(DeepDiscoveryProgress),
) -> Result<DeepDiscoveryCompletion, AgentShowError> {
    let started = Instant::now();
    let catalog = AgentDefinitionCatalog::built_in()?;
    let traversal = traverse_deep_roots(&catalog, roots, cancellation, |progress| {
        if progress.phase != DeepDiscoveryPhase::Completed {
            on_progress(progress);
        }
    })?;
    if traversal.cancelled {
        return Ok(DeepDiscoveryCompletion::Cancelled);
    }

    let root_labels = traversal
        .roots
        .iter()
        .map(|root| root.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    on_progress(DeepDiscoveryProgress {
        roots: root_labels.clone(),
        processed_count: traversal.processed_count,
        candidate_count: u64::try_from(traversal.candidates.len()).unwrap_or(u64::MAX),
        phase: DeepDiscoveryPhase::Consolidating,
        finished: false,
        cancelled: false,
    });
    if cancellation.is_cancelled() {
        on_progress(cancelled_progress(
            root_labels,
            traversal.processed_count,
            traversal.candidates.len(),
        ));
        return Ok(DeepDiscoveryCompletion::Cancelled);
    }

    let repository = SnapshotRepository::open(&database_path)?;
    let cached_package_records = repository.package_record_cache()?;
    let cached_skill_manifests = repository.skill_manifest_cache()?;
    let cached_mcp_configs = repository.mcp_config_cache()?;
    let discovery = discover_windows_evidence_incremental(
        &catalog,
        &environment.windows,
        &cached_package_records,
    );
    if cancellation.is_cancelled() {
        on_progress(cancelled_progress(
            root_labels,
            traversal.processed_count,
            traversal.candidates.len(),
        ));
        return Ok(DeepDiscoveryCompletion::Cancelled);
    }
    let skills = discover_skill_occurrences_incremental(
        &catalog,
        &SkillDiscoveryEnvironment::from_parts(
            environment.variables.clone(),
            traversal.project_roots.clone(),
        ),
        &cached_skill_manifests,
    );
    if cancellation.is_cancelled() {
        on_progress(cancelled_progress(
            root_labels,
            traversal.processed_count,
            traversal.candidates.len(),
        ));
        return Ok(DeepDiscoveryCompletion::Cancelled);
    }
    let mcp = discover_mcp_occurrences_incremental(
        &catalog,
        &McpDiscoveryEnvironment::from_parts(
            environment.variables.clone(),
            traversal.project_roots,
        ),
        &cached_mcp_configs,
    );
    if cancellation.is_cancelled() {
        on_progress(cancelled_progress(
            root_labels,
            traversal.processed_count,
            traversal.candidates.len(),
        ));
        return Ok(DeepDiscoveryCompletion::Cancelled);
    }

    let mut evidence = discovery.evidence;
    evidence.extend(traversal.candidates.iter().map(|candidate| {
        DiscoveryEvidence::new(
            &candidate.agent_id,
            EvidenceKind::CandidatePath,
            candidate.path.as_os_str().to_string_lossy(),
            "深度发现候选路径",
        )
        .with_selected_by_path(false)
    }));
    let scanned_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    persist_discovery(
        database_path,
        &scanned_at,
        duration_ms,
        "deep-discovery",
        DiscoveryPayload {
            evidence,
            package_records: discovery.package_records,
            skills: skills.occurrences,
            skill_manifest_cache: skills.manifest_cache,
            mcp,
        },
    )?;
    on_progress(DeepDiscoveryProgress {
        roots: root_labels,
        processed_count: traversal.processed_count,
        candidate_count: u64::try_from(traversal.candidates.len()).unwrap_or(u64::MAX),
        phase: DeepDiscoveryPhase::Completed,
        finished: true,
        cancelled: false,
    });
    Ok(DeepDiscoveryCompletion::Completed)
}

fn cancelled_progress(
    roots: Vec<String>,
    processed_count: u64,
    candidate_count: usize,
) -> DeepDiscoveryProgress {
    DeepDiscoveryProgress {
        roots,
        processed_count,
        candidate_count: u64::try_from(candidate_count).unwrap_or(u64::MAX),
        phase: DeepDiscoveryPhase::Cancelled,
        finished: true,
        cancelled: true,
    }
}

#[derive(Default)]
struct DiscoveryPayload {
    evidence: Vec<DiscoveryEvidence>,
    package_records: Vec<PackageRecordCacheEntry>,
    skills: Vec<SkillOccurrence>,
    skill_manifest_cache: Vec<SkillManifestCacheEntry>,
    mcp: McpDiscoveryResult,
}

fn persist_discovery(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    duration_ms: u64,
    source: &str,
    payload: DiscoveryPayload,
) -> Result<(), AgentShowError> {
    let mut connection = Connection::open(database_path)?;
    migrate(&connection)?;
    let transaction = connection.transaction()?;
    let catalog = AgentDefinitionCatalog::built_in()?;
    let DiscoveryPayload {
        evidence,
        package_records,
        skills,
        skill_manifest_cache,
        mcp,
    } = payload;

    transaction.execute("DELETE FROM skill_visibility", [])?;
    transaction.execute("DELETE FROM skill_name_conflicts", [])?;
    transaction.execute("DELETE FROM skill_occurrences", [])?;
    transaction.execute("DELETE FROM skill_assets", [])?;
    transaction.execute("DELETE FROM runtime_installations", [])?;
    transaction.execute("DELETE FROM discovery_evidence", [])?;
    transaction.execute("DELETE FROM agent_runtimes", [])?;
    transaction.execute("DELETE FROM discovery_file_cache", [])?;
    transaction.execute("DELETE FROM skill_file_cache", [])?;
    transaction.execute("DELETE FROM mcp_visibility", [])?;
    transaction.execute("DELETE FROM mcp_name_conflicts", [])?;
    transaction.execute("DELETE FROM mcp_occurrences", [])?;
    transaction.execute("DELETE FROM mcp_assets", [])?;
    transaction.execute("DELETE FROM mcp_source_findings", [])?;
    transaction.execute("DELETE FROM mcp_config_cache", [])?;

    for (ordinal, definition) in catalog.agents().iter().enumerate() {
        let agent_id = definition.id.as_str();
        let agent_evidence: Vec<_> = evidence
            .iter()
            .filter(|item| item.agent_id == agent_id)
            .collect();
        let presence = derive_presence(&agent_evidence);
        transaction.execute(
            "INSERT INTO agent_runtimes
                (id, name, presence, ordinal, skill_count, mcp_count, warning_count)
             VALUES (?1, ?2, ?3, ?4, 0, 0, 0)",
            params![
                agent_id,
                definition.name,
                presence_as_str(presence),
                ordinal as i64
            ],
        )?;

        for (evidence_ordinal, item) in agent_evidence.iter().enumerate() {
            transaction.execute(
                "INSERT INTO discovery_evidence
                    (agent_id, kind, path, detail, ordinal)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    agent_id,
                    item.kind.as_str(),
                    item.path,
                    item.detail,
                    evidence_ordinal as i64
                ],
            )?;

            if matches!(
                item.kind,
                EvidenceKind::PathCommand | EvidenceKind::InstallationRecord
            ) {
                transaction.execute(
                    "INSERT INTO runtime_installations
                        (agent_id, path, selected_by_path, version, ordinal)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        agent_id,
                        item.path,
                        item.selected_by_path,
                        item.version.as_deref(),
                        evidence_ordinal as i64,
                    ],
                )?;
            }
        }
    }

    persist_skills(&transaction, &skills)?;
    persist_mcps(&transaction, &mcp.occurrences, &mcp.findings)?;

    transaction.execute(
        "INSERT INTO scan_metadata (id, scanned_at, source, duration_ms)
         VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET
           scanned_at = excluded.scanned_at,
           source = excluded.source,
           duration_ms = excluded.duration_ms",
        params![scanned_at, source, duration_ms],
    )?;
    for record in package_records {
        transaction.execute(
            "INSERT INTO discovery_file_cache
                (path, size_bytes, modified_unix_ms, package_name, version)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                record.path,
                record.size_bytes,
                record.modified_unix_ms,
                record.package_name,
                record.version,
            ],
        )?;
    }
    for record in skill_manifest_cache {
        transaction.execute(
            "INSERT INTO skill_file_cache
                (manifest_path, size_bytes, modified_unix_ms, name, description,
                 fingerprint, validity, validity_detail)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.manifest_path,
                record.size_bytes,
                record.modified_unix_ms,
                record.name,
                record.description.as_deref(),
                record.fingerprint.as_deref(),
                record.validity.as_str(),
                record.validity_detail,
            ],
        )?;
    }
    for record in mcp.config_cache {
        transaction.execute(
            "INSERT INTO mcp_config_cache
                (agent_id, config_path, scope, project_root, size_bytes, modified_unix_ms,
                 servers_json, finding_validity, finding_detail)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                record.agent_id,
                record.config_path,
                record.scope.as_str(),
                record.project_root.as_deref().unwrap_or_default(),
                record.size_bytes,
                record.modified_unix_ms,
                serde_json::to_string(&record.servers).expect("sanitized MCP servers serialize"),
                record
                    .finding
                    .as_ref()
                    .map(|finding| finding.validity.as_str()),
                record
                    .finding
                    .as_ref()
                    .map(|finding| finding.detail.as_str()),
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

fn migrate(connection: &Connection) -> Result<(), rusqlite::Error> {
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS scan_metadata (
           id INTEGER PRIMARY KEY CHECK (id = 1),
           scanned_at TEXT NOT NULL,
           source TEXT NOT NULL,
           duration_ms INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS agent_runtimes (
           id TEXT PRIMARY KEY,
           name TEXT NOT NULL,
           presence TEXT NOT NULL,
           ordinal INTEGER NOT NULL,
           skill_count INTEGER NOT NULL DEFAULT 0,
           mcp_count INTEGER NOT NULL DEFAULT 0,
           warning_count INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS runtime_installations (
           id INTEGER PRIMARY KEY,
           agent_id TEXT NOT NULL REFERENCES agent_runtimes(id) ON DELETE CASCADE,
           path TEXT NOT NULL,
           selected_by_path INTEGER NOT NULL,
           version TEXT,
           ordinal INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS discovery_evidence (
           id INTEGER PRIMARY KEY,
           agent_id TEXT NOT NULL REFERENCES agent_runtimes(id) ON DELETE CASCADE,
           kind TEXT NOT NULL,
           path TEXT NOT NULL,
           detail TEXT NOT NULL,
           ordinal INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS discovery_file_cache (
           path TEXT PRIMARY KEY,
           size_bytes INTEGER NOT NULL,
           modified_unix_ms INTEGER NOT NULL,
           package_name TEXT NOT NULL,
           version TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS skill_assets (
           id TEXT PRIMARY KEY,
           name TEXT NOT NULL,
           description TEXT,
           fingerprint TEXT
         );
         CREATE TABLE IF NOT EXISTS skill_occurrences (
           id INTEGER PRIMARY KEY,
           asset_id TEXT NOT NULL REFERENCES skill_assets(id) ON DELETE CASCADE,
           source_path TEXT NOT NULL,
           manifest_path TEXT NOT NULL,
           scope TEXT NOT NULL,
           project_root TEXT,
           fingerprint TEXT,
           validity TEXT NOT NULL,
           validity_detail TEXT NOT NULL,
           size_bytes INTEGER NOT NULL,
           modified_unix_ms INTEGER NOT NULL,
           UNIQUE(scope, manifest_path, project_root)
         );
         CREATE TABLE IF NOT EXISTS skill_visibility (
           occurrence_id INTEGER NOT NULL REFERENCES skill_occurrences(id) ON DELETE CASCADE,
           asset_id TEXT NOT NULL REFERENCES skill_assets(id) ON DELETE CASCADE,
           agent_id TEXT NOT NULL REFERENCES agent_runtimes(id) ON DELETE CASCADE,
           scope TEXT NOT NULL,
           PRIMARY KEY (occurrence_id, agent_id)
         );
         CREATE TABLE IF NOT EXISTS skill_name_conflicts (
           normalized_name TEXT NOT NULL,
           asset_id TEXT NOT NULL REFERENCES skill_assets(id) ON DELETE CASCADE,
           PRIMARY KEY (normalized_name, asset_id)
         );
         CREATE TABLE IF NOT EXISTS skill_file_cache (
           manifest_path TEXT PRIMARY KEY,
           size_bytes INTEGER NOT NULL,
           modified_unix_ms INTEGER NOT NULL,
           name TEXT NOT NULL,
           description TEXT,
           fingerprint TEXT,
           validity TEXT NOT NULL,
           validity_detail TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS mcp_assets (
           id TEXT PRIMARY KEY,
           name TEXT NOT NULL,
           transport TEXT NOT NULL,
           command TEXT,
           endpoint TEXT,
           environment_names_json TEXT NOT NULL,
           header_names_json TEXT NOT NULL,
           argument_count INTEGER NOT NULL,
           redacted_argument_count INTEGER NOT NULL,
           fingerprint TEXT
         );
         CREATE TABLE IF NOT EXISTS mcp_occurrences (
           id INTEGER PRIMARY KEY,
           asset_id TEXT NOT NULL REFERENCES mcp_assets(id) ON DELETE CASCADE,
           config_path TEXT NOT NULL,
           scope TEXT NOT NULL,
           project_root TEXT,
           validity TEXT NOT NULL,
           validity_detail TEXT NOT NULL,
           UNIQUE(asset_id, config_path, scope, project_root)
         );
         CREATE TABLE IF NOT EXISTS mcp_visibility (
           occurrence_id INTEGER NOT NULL REFERENCES mcp_occurrences(id) ON DELETE CASCADE,
           asset_id TEXT NOT NULL REFERENCES mcp_assets(id) ON DELETE CASCADE,
           agent_id TEXT NOT NULL REFERENCES agent_runtimes(id) ON DELETE CASCADE,
           scope TEXT NOT NULL,
           PRIMARY KEY (occurrence_id, agent_id)
         );
         CREATE TABLE IF NOT EXISTS mcp_name_conflicts (
           normalized_name TEXT NOT NULL,
           asset_id TEXT NOT NULL REFERENCES mcp_assets(id) ON DELETE CASCADE,
           PRIMARY KEY (normalized_name, asset_id)
         );
         CREATE TABLE IF NOT EXISTS mcp_source_findings (
           id INTEGER PRIMARY KEY,
           agent_id TEXT NOT NULL REFERENCES agent_runtimes(id) ON DELETE CASCADE,
           config_path TEXT NOT NULL,
           scope TEXT NOT NULL,
           project_root TEXT,
           validity TEXT NOT NULL,
           detail TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS mcp_config_cache (
           agent_id TEXT NOT NULL,
           config_path TEXT NOT NULL,
           scope TEXT NOT NULL,
           project_root TEXT NOT NULL DEFAULT '',
           size_bytes INTEGER NOT NULL,
           modified_unix_ms INTEGER NOT NULL,
           servers_json TEXT NOT NULL,
           finding_validity TEXT,
           finding_detail TEXT,
           PRIMARY KEY (agent_id, config_path, scope, project_root)
         );",
    )?;
    ensure_column(
        connection,
        "scan_metadata",
        "duration_ms",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(connection, "runtime_installations", "version", "TEXT")?;
    Ok(())
}

struct PhysicalOccurrence<'a> {
    occurrence: &'a SkillOccurrence,
    agent_ids: BTreeSet<&'a str>,
}

fn persist_skills(
    transaction: &Transaction<'_>,
    skills: &[SkillOccurrence],
) -> Result<(), rusqlite::Error> {
    let mut physical = BTreeMap::<String, PhysicalOccurrence<'_>>::new();
    for occurrence in skills {
        let key = format!(
            "{}|{}|{}",
            occurrence.scope.as_str(),
            occurrence.project_root.as_deref().unwrap_or_default(),
            occurrence.manifest_path.to_lowercase()
        );
        physical
            .entry(key)
            .and_modify(|item| {
                item.agent_ids.insert(&occurrence.agent_id);
            })
            .or_insert_with(|| PhysicalOccurrence {
                occurrence,
                agent_ids: BTreeSet::from([occurrence.agent_id.as_str()]),
            });
    }

    let mut asset_by_physical = BTreeMap::<String, String>::new();
    let mut assets = BTreeMap::<String, &SkillOccurrence>::new();
    for (physical_key, item) in &physical {
        let identity = item.occurrence.fingerprint.as_ref().map_or_else(
            || format!("occurrence:{physical_key}"),
            |value| format!("sha256:{value}"),
        );
        let asset_id = stable_id("skill", &identity);
        asset_by_physical.insert(physical_key.clone(), asset_id.clone());
        assets.entry(asset_id).or_insert(item.occurrence);
    }

    for (asset_id, occurrence) in &assets {
        transaction.execute(
            "INSERT INTO skill_assets (id, name, description, fingerprint)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                asset_id,
                occurrence.name,
                occurrence.description.as_deref(),
                occurrence.fingerprint.as_deref()
            ],
        )?;
    }

    let mut names = BTreeMap::<String, Vec<String>>::new();
    for (asset_id, occurrence) in &assets {
        names
            .entry(occurrence.name.trim().to_lowercase())
            .or_default()
            .push(asset_id.clone());
    }
    for (normalized_name, asset_ids) in names {
        if asset_ids.len() < 2 {
            continue;
        }
        for asset_id in asset_ids {
            transaction.execute(
                "INSERT INTO skill_name_conflicts (normalized_name, asset_id)
                 VALUES (?1, ?2)",
                params![normalized_name, asset_id],
            )?;
        }
    }

    for (physical_key, item) in physical {
        let asset_id = &asset_by_physical[&physical_key];
        let occurrence = item.occurrence;
        transaction.execute(
            "INSERT INTO skill_occurrences
                (asset_id, source_path, manifest_path, scope, project_root, fingerprint,
                 validity, validity_detail, size_bytes, modified_unix_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                asset_id,
                occurrence.source_path,
                occurrence.manifest_path,
                occurrence.scope.as_str(),
                occurrence.project_root.as_deref(),
                occurrence.fingerprint.as_deref(),
                occurrence.validity.as_str(),
                occurrence.validity_detail,
                occurrence.size_bytes,
                occurrence.modified_unix_ms
            ],
        )?;
        let occurrence_id = transaction.last_insert_rowid();
        for agent_id in item.agent_ids {
            transaction.execute(
                "INSERT INTO skill_visibility (occurrence_id, asset_id, agent_id, scope)
                 VALUES (?1, ?2, ?3, ?4)",
                params![occurrence_id, asset_id, agent_id, occurrence.scope.as_str()],
            )?;
        }
    }

    transaction.execute(
        "UPDATE agent_runtimes
         SET skill_count = (
           SELECT COUNT(DISTINCT asset_id)
           FROM skill_visibility
           WHERE skill_visibility.agent_id = agent_runtimes.id
         ),
         warning_count = (
           SELECT COUNT(DISTINCT skill_occurrences.id)
           FROM skill_occurrences
           JOIN skill_visibility ON skill_visibility.occurrence_id = skill_occurrences.id
           WHERE skill_visibility.agent_id = agent_runtimes.id
             AND skill_occurrences.validity != 'valid'
         )",
        [],
    )?;
    Ok(())
}

struct PhysicalMcpOccurrence<'a> {
    occurrence: &'a McpOccurrence,
    agent_ids: BTreeSet<&'a str>,
}

fn persist_mcps(
    transaction: &Transaction<'_>,
    occurrences: &[McpOccurrence],
    findings: &[McpSourceFinding],
) -> Result<(), rusqlite::Error> {
    let mut physical = BTreeMap::<String, PhysicalMcpOccurrence<'_>>::new();
    for occurrence in occurrences {
        let key = format!(
            "{}|{}|{}|{}",
            occurrence.scope.as_str(),
            occurrence.project_root.as_deref().unwrap_or_default(),
            occurrence.config_path.to_lowercase(),
            occurrence.server.name.trim().to_lowercase(),
        );
        physical
            .entry(key)
            .and_modify(|item| {
                item.agent_ids.insert(&occurrence.agent_id);
            })
            .or_insert_with(|| PhysicalMcpOccurrence {
                occurrence,
                agent_ids: BTreeSet::from([occurrence.agent_id.as_str()]),
            });
    }

    let mut asset_by_physical = BTreeMap::<String, String>::new();
    let mut assets = BTreeMap::<String, &McpOccurrence>::new();
    for (physical_key, item) in &physical {
        let identity = item.occurrence.server.fingerprint.as_ref().map_or_else(
            || format!("occurrence:{physical_key}"),
            |value| format!("sha256:{value}"),
        );
        let asset_id = stable_id("mcp", &identity);
        asset_by_physical.insert(physical_key.clone(), asset_id.clone());
        assets.entry(asset_id).or_insert(item.occurrence);
    }

    for (asset_id, occurrence) in &assets {
        let server = &occurrence.server;
        transaction.execute(
            "INSERT INTO mcp_assets
                (id, name, transport, command, endpoint, environment_names_json,
                 header_names_json, argument_count, redacted_argument_count, fingerprint)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                asset_id,
                server.name,
                server.transport.as_str(),
                server.command.as_deref(),
                server.endpoint.as_deref(),
                serde_json::to_string(&server.environment_names)
                    .expect("environment names serialize"),
                serde_json::to_string(&server.header_names).expect("header names serialize"),
                server.argument_count,
                server.redacted_argument_count,
                server.fingerprint.as_deref(),
            ],
        )?;
    }

    let mut names = BTreeMap::<String, Vec<String>>::new();
    for (asset_id, occurrence) in &assets {
        names
            .entry(occurrence.server.name.trim().to_lowercase())
            .or_default()
            .push(asset_id.clone());
    }
    for (normalized_name, asset_ids) in names {
        if asset_ids.len() < 2 {
            continue;
        }
        for asset_id in asset_ids {
            transaction.execute(
                "INSERT INTO mcp_name_conflicts (normalized_name, asset_id)
                 VALUES (?1, ?2)",
                params![normalized_name, asset_id],
            )?;
        }
    }

    for (physical_key, item) in physical {
        let asset_id = &asset_by_physical[&physical_key];
        let occurrence = item.occurrence;
        transaction.execute(
            "INSERT INTO mcp_occurrences
                (asset_id, config_path, scope, project_root, validity, validity_detail)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                asset_id,
                occurrence.config_path,
                occurrence.scope.as_str(),
                occurrence.project_root.as_deref(),
                occurrence.server.validity.as_str(),
                occurrence.server.validity_detail,
            ],
        )?;
        let occurrence_id = transaction.last_insert_rowid();
        for agent_id in item.agent_ids {
            transaction.execute(
                "INSERT INTO mcp_visibility (occurrence_id, asset_id, agent_id, scope)
                 VALUES (?1, ?2, ?3, ?4)",
                params![occurrence_id, asset_id, agent_id, occurrence.scope.as_str()],
            )?;
        }
    }

    for finding in findings {
        transaction.execute(
            "INSERT INTO mcp_source_findings
                (agent_id, config_path, scope, project_root, validity, detail)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                finding.agent_id,
                finding.config_path,
                finding.scope.as_str(),
                finding.project_root.as_deref(),
                finding.validity.as_str(),
                finding.detail,
            ],
        )?;
    }

    transaction.execute(
        "UPDATE agent_runtimes
         SET mcp_count = (
           SELECT COUNT(DISTINCT asset_id)
           FROM mcp_visibility
           WHERE mcp_visibility.agent_id = agent_runtimes.id
         ),
         warning_count = warning_count + (
           SELECT COUNT(DISTINCT mcp_occurrences.id)
           FROM mcp_occurrences
           JOIN mcp_visibility ON mcp_visibility.occurrence_id = mcp_occurrences.id
           WHERE mcp_visibility.agent_id = agent_runtimes.id
             AND mcp_occurrences.validity != 'valid'
         ) + (
           SELECT COUNT(*)
           FROM mcp_source_findings
           WHERE mcp_source_findings.agent_id = agent_runtimes.id
             AND mcp_source_findings.validity != 'valid'
         )",
        [],
    )?;
    Ok(())
}

fn stable_id(prefix: &str, identity: &str) -> String {
    format!("{prefix}:{:x}", Sha256::digest(identity.as_bytes()))
}

fn query_skill_occurrences(
    connection: &Connection,
    asset_id: &str,
) -> Result<Vec<SkillOccurrenceDto>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT id, source_path, scope, project_root, fingerprint, validity, validity_detail
         FROM skill_occurrences
         WHERE asset_id = ?1
         ORDER BY lower(source_path), id",
    )?;
    statement
        .query_map([asset_id], |row| {
            let occurrence_id = row.get::<_, i64>(0)?;
            Ok(SkillOccurrenceDto {
                id: occurrence_id,
                source_path: row.get(1)?,
                scope: parse_asset_scope(&row.get::<_, String>(2)?),
                project_root: row.get(3)?,
                fingerprint: row.get(4)?,
                validity: parse_static_validity(&row.get::<_, String>(5)?),
                validity_detail: row.get(6)?,
                agent_ids: query_skill_agent_ids(connection, occurrence_id)?,
            })
        })?
        .collect()
}

fn query_skill_agent_ids(
    connection: &Connection,
    occurrence_id: i64,
) -> Result<Vec<String>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT agent_id FROM skill_visibility
         WHERE occurrence_id = ?1
         ORDER BY agent_id",
    )?;
    statement
        .query_map([occurrence_id], |row| row.get(0))?
        .collect()
}

fn query_mcp_occurrences(
    connection: &Connection,
    asset_id: &str,
) -> Result<Vec<McpOccurrenceDto>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT id, config_path, scope, project_root, validity, validity_detail
         FROM mcp_occurrences
         WHERE asset_id = ?1
         ORDER BY lower(config_path), id",
    )?;
    statement
        .query_map([asset_id], |row| {
            let occurrence_id = row.get::<_, i64>(0)?;
            Ok(McpOccurrenceDto {
                id: occurrence_id,
                config_path: row.get(1)?,
                scope: parse_asset_scope(&row.get::<_, String>(2)?),
                project_root: row.get(3)?,
                validity: parse_static_validity(&row.get::<_, String>(4)?),
                validity_detail: row.get(5)?,
                agent_ids: query_mcp_agent_ids(connection, occurrence_id)?,
            })
        })?
        .collect()
}

fn query_mcp_agent_ids(
    connection: &Connection,
    occurrence_id: i64,
) -> Result<Vec<String>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT agent_id FROM mcp_visibility
         WHERE occurrence_id = ?1
         ORDER BY agent_id",
    )?;
    statement
        .query_map([occurrence_id], |row| row.get(0))?
        .collect()
}

fn parse_asset_scope(value: &str) -> AssetScope {
    match value {
        "project" => AssetScope::Project,
        _ => AssetScope::User,
    }
}

fn parse_static_validity(value: &str) -> StaticValidity {
    match value {
        "valid" => StaticValidity::Valid,
        "warning" => StaticValidity::Warning,
        "invalid" => StaticValidity::Invalid,
        _ => StaticValidity::Unknown,
    }
}

fn parse_mcp_transport(value: &str) -> McpTransport {
    match value {
        "stdio" => McpTransport::Stdio,
        "streamable-http" => McpTransport::StreamableHttp,
        "sse" => McpTransport::Sse,
        _ => McpTransport::Unknown,
    }
}

fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<(), rusqlite::Error> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !columns.iter().any(|existing| existing == column) {
        connection.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN {column} {definition}"
        ))?;
    }
    Ok(())
}

fn derive_presence(evidence: &[&DiscoveryEvidenceFixture]) -> AgentPresence {
    if evidence
        .iter()
        .any(|item| item.kind == EvidenceKind::PathCommand)
    {
        AgentPresence::CommandAvailable
    } else if evidence
        .iter()
        .any(|item| item.kind == EvidenceKind::InstallationRecord)
    {
        AgentPresence::InstallationFound
    } else if evidence
        .iter()
        .any(|item| item.kind == EvidenceKind::ConfigDirectory)
    {
        AgentPresence::ConfigOnly
    } else if evidence
        .iter()
        .any(|item| item.kind == EvidenceKind::CandidatePath)
    {
        AgentPresence::Candidate
    } else {
        AgentPresence::NotFound
    }
}

fn presence_as_str(presence: AgentPresence) -> &'static str {
    match presence {
        AgentPresence::CommandAvailable => "command-available",
        AgentPresence::InstallationFound => "installation-found",
        AgentPresence::ConfigOnly => "config-only",
        AgentPresence::Candidate => "candidate",
        AgentPresence::NotFound => "not-found",
    }
}

fn parse_presence(value: &str) -> AgentPresence {
    match value {
        "command-available" => AgentPresence::CommandAvailable,
        "installation-found" => AgentPresence::InstallationFound,
        "config-only" => AgentPresence::ConfigOnly,
        "candidate" => AgentPresence::Candidate,
        _ => AgentPresence::NotFound,
    }
}

fn query_installations(
    connection: &Connection,
    agent_id: &str,
) -> Result<Vec<RuntimeInstallationDto>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT path, selected_by_path, version
         FROM runtime_installations
         WHERE agent_id = ?1
         ORDER BY ordinal",
    )?;
    statement
        .query_map([agent_id], |row| {
            Ok(RuntimeInstallationDto {
                path: row.get(0)?,
                selected_by_path: row.get(1)?,
                version: row.get(2)?,
            })
        })?
        .collect()
}

fn query_evidence(
    connection: &Connection,
    agent_id: &str,
) -> Result<Vec<DiscoveryEvidenceDto>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT kind, path, detail
         FROM discovery_evidence
         WHERE agent_id = ?1
         ORDER BY ordinal",
    )?;
    statement
        .query_map([agent_id], |row| {
            Ok(DiscoveryEvidenceDto {
                kind: row.get(0)?,
                path: row.get(1)?,
                detail: row.get(2)?,
            })
        })?
        .collect()
}
