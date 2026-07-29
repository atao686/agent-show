//! Agent Show native core.
//!
//! The core owns discovery conclusions and persisted, frontend-safe snapshots.
//! Platform evidence sources feed this boundary; they never execute an Agent.

mod desktop;
pub mod windows;

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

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
    DefinitionCatalog(#[from] serde_json::Error),
    #[error("scan timestamp could not be formatted")]
    Timestamp(#[from] time::error::Format),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentDefinitionCatalog {
    #[allow(dead_code)]
    schema_version: u32,
    agents: Vec<AgentDefinition>,
}

impl AgentDefinitionCatalog {
    pub fn built_in() -> Result<Self, AgentShowError> {
        Ok(serde_json::from_str(BUILT_IN_AGENT_DEFINITIONS)?)
    }

    pub fn agents(&self) -> &[AgentDefinition] {
        &self.agents
    }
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
}

pub fn run_fixture_discovery(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    evidence: Vec<DiscoveryEvidenceFixture>,
) -> Result<(), AgentShowError> {
    persist_discovery(database_path, scanned_at, 0, evidence, Vec::new())
}

pub fn run_windows_quick_discovery(database_path: impl AsRef<Path>) -> Result<(), AgentShowError> {
    let started = Instant::now();
    let repository = SnapshotRepository::open(&database_path)?;
    let cached_package_records = repository.package_record_cache()?;
    let catalog = AgentDefinitionCatalog::built_in()?;
    let discovery = discover_windows_evidence_incremental(
        &catalog,
        &WindowsEnvironment::current(),
        &cached_package_records,
    );
    let scanned_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    persist_discovery(
        database_path,
        &scanned_at,
        duration_ms,
        discovery.evidence,
        discovery.package_records,
    )
}

fn persist_discovery(
    database_path: impl AsRef<Path>,
    scanned_at: &str,
    duration_ms: u64,
    evidence: Vec<DiscoveryEvidence>,
    package_records: Vec<PackageRecordCacheEntry>,
) -> Result<(), AgentShowError> {
    let mut connection = Connection::open(database_path)?;
    migrate(&connection)?;
    let transaction = connection.transaction()?;
    let catalog = AgentDefinitionCatalog::built_in()?;

    transaction.execute("DELETE FROM runtime_installations", [])?;
    transaction.execute("DELETE FROM discovery_evidence", [])?;
    transaction.execute("DELETE FROM agent_runtimes", [])?;
    transaction.execute("DELETE FROM discovery_file_cache", [])?;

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

    transaction.execute(
        "INSERT INTO scan_metadata (id, scanned_at, source, duration_ms)
         VALUES (1, ?1, 'quick-discovery', ?2)
         ON CONFLICT(id) DO UPDATE SET
           scanned_at = excluded.scanned_at,
           source = excluded.source,
           duration_ms = excluded.duration_ms",
        params![scanned_at, duration_ms],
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
