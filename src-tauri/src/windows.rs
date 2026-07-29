//! Read-only Windows quick-discovery evidence sources.
//!
//! This module intentionally uses filesystem and environment metadata only. It
//! never launches an Agent command or reads Agent configuration contents.

use std::{
    collections::{HashMap, HashSet},
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde::Deserialize;

use crate::{AgentDefinition, AgentDefinitionCatalog, DiscoveryEvidence, EvidenceKind};

const MAX_PACKAGE_RECORD_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct WindowsEnvironment {
    path_entries: Vec<PathBuf>,
    variables: HashMap<String, OsString>,
}

impl WindowsEnvironment {
    pub fn current() -> Self {
        let path_entries = env::var_os("PATH")
            .as_deref()
            .map(env::split_paths)
            .into_iter()
            .flatten()
            .filter(|path| !path.as_os_str().is_empty())
            .collect();
        let variables = env::vars_os()
            .filter_map(|(name, value)| {
                name.to_str().map(|name| (name.to_ascii_uppercase(), value))
            })
            .collect();
        Self {
            path_entries,
            variables,
        }
    }

    pub fn from_parts(
        path_entries: Vec<PathBuf>,
        variables: impl IntoIterator<Item = (String, OsString)>,
    ) -> Self {
        Self {
            path_entries,
            variables: variables
                .into_iter()
                .map(|(name, value)| (name.to_ascii_uppercase(), value))
                .collect(),
        }
    }
}

pub fn discover_windows_evidence(
    catalog: &AgentDefinitionCatalog,
    environment: &WindowsEnvironment,
) -> Vec<DiscoveryEvidence> {
    discover_windows_evidence_incremental(catalog, environment, &[]).evidence
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRecordCacheEntry {
    pub path: String,
    pub size_bytes: u64,
    pub modified_unix_ms: u64,
    pub package_name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsDiscoveryResult {
    pub evidence: Vec<DiscoveryEvidence>,
    pub package_records: Vec<PackageRecordCacheEntry>,
    pub reused_package_records: usize,
}

pub fn discover_windows_evidence_incremental(
    catalog: &AgentDefinitionCatalog,
    environment: &WindowsEnvironment,
    cached_package_records: &[PackageRecordCacheEntry],
) -> WindowsDiscoveryResult {
    let cached_by_path: HashMap<_, _> = cached_package_records
        .iter()
        .map(|record| (record.path.to_lowercase(), record))
        .collect();
    let mut package_records = Vec::new();
    let mut reused_package_records = 0;
    let evidence = catalog
        .agents()
        .iter()
        .flat_map(|definition| {
            discover_agent(
                definition,
                environment,
                &cached_by_path,
                &mut package_records,
                &mut reused_package_records,
            )
        })
        .collect();
    WindowsDiscoveryResult {
        evidence,
        package_records,
        reused_package_records,
    }
}

fn discover_agent(
    definition: &AgentDefinition,
    environment: &WindowsEnvironment,
    cached_package_records: &HashMap<String, &PackageRecordCacheEntry>,
    discovered_package_records: &mut Vec<PackageRecordCacheEntry>,
    reused_package_records: &mut usize,
) -> Vec<DiscoveryEvidence> {
    let mut evidence = Vec::new();
    let mut seen_path_directories = HashSet::new();
    let mut selected_path_command = false;

    for path_directory in &environment.path_entries {
        let directory_key = windows_path_key(path_directory);
        if !seen_path_directories.insert(directory_key) {
            continue;
        }

        let package_record = find_package_record(
            path_directory,
            &definition.package_names,
            cached_package_records,
        );
        if let Some(command_path) = find_command(path_directory, &definition.command_candidates) {
            let selected = !selected_path_command;
            selected_path_command = true;
            let mut item = DiscoveryEvidence::new(
                &definition.id,
                EvidenceKind::PathCommand,
                path_string(&command_path),
                if selected {
                    "当前 PATH 命中"
                } else {
                    "PATH 中的其他命令实例"
                },
            )
            .with_selected_by_path(selected);
            if let Some((record, reused)) = package_record {
                item = item.with_version(&record.version);
                discovered_package_records.push(record.into_cache_entry());
                *reused_package_records += usize::from(reused);
            }
            evidence.push(item);
        } else if let Some((record, reused)) = package_record {
            evidence.push(
                DiscoveryEvidence::new(
                    &definition.id,
                    EvidenceKind::InstallationRecord,
                    path_string(&record.path),
                    format!("可信包记录 {}", record.name),
                )
                .with_selected_by_path(false)
                .with_version(&record.version),
            );
            discovered_package_records.push(record.into_cache_entry());
            *reused_package_records += usize::from(reused);
        }
    }

    let mut seen_config_paths = HashSet::new();
    for configured_path in &definition.config_evidence {
        let Some(path) = expand_definition_path(configured_path, environment) else {
            continue;
        };
        if !seen_config_paths.insert(windows_path_key(&path)) {
            continue;
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        let detail = if metadata.is_dir() {
            "发现标准配置目录"
        } else if metadata.is_file() {
            "发现标准配置文件"
        } else {
            continue;
        };
        evidence.push(
            DiscoveryEvidence::new(
                &definition.id,
                EvidenceKind::ConfigDirectory,
                path_string(&path),
                detail,
            )
            .with_selected_by_path(false),
        );
    }

    evidence
}

fn find_command(directory: &Path, candidates: &[String]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(|candidate| directory.join(candidate))
        .find(|candidate| fs::metadata(candidate).is_ok_and(|metadata| metadata.is_file()))
}

#[derive(Debug)]
struct PackageRecord {
    path: PathBuf,
    name: String,
    version: String,
    size_bytes: u64,
    modified_unix_ms: u64,
}

impl PackageRecord {
    fn into_cache_entry(self) -> PackageRecordCacheEntry {
        PackageRecordCacheEntry {
            path: path_string(&self.path),
            size_bytes: self.size_bytes,
            modified_unix_ms: self.modified_unix_ms,
            package_name: self.name,
            version: self.version,
        }
    }
}

#[derive(Debug, Deserialize)]
struct PackageRecordBody {
    name: String,
    version: String,
}

fn find_package_record(
    directory: &Path,
    package_names: &[String],
    cached_package_records: &HashMap<String, &PackageRecordCacheEntry>,
) -> Option<(PackageRecord, bool)> {
    package_names.iter().find_map(|expected_name| {
        let package_path = expected_name
            .split('/')
            .fold(directory.join("node_modules"), |path, component| {
                path.join(component)
            })
            .join("package.json");
        let metadata = fs::metadata(&package_path).ok()?;
        if !metadata.is_file() || metadata.len() > MAX_PACKAGE_RECORD_BYTES {
            return None;
        }
        let size_bytes = metadata.len();
        let modified_unix_ms = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |duration| duration.as_millis() as u64);
        if let Some(cached) = cached_package_records.get(&path_string(&package_path).to_lowercase())
            && cached.size_bytes == size_bytes
            && cached.modified_unix_ms == modified_unix_ms
            && cached.package_name.eq_ignore_ascii_case(expected_name)
        {
            return Some((
                PackageRecord {
                    path: package_path,
                    name: cached.package_name.clone(),
                    version: cached.version.clone(),
                    size_bytes,
                    modified_unix_ms,
                },
                true,
            ));
        }
        let body: PackageRecordBody =
            serde_json::from_str(&fs::read_to_string(&package_path).ok()?).ok()?;
        if !body.name.eq_ignore_ascii_case(expected_name) || body.version.trim().is_empty() {
            return None;
        }
        Some((
            PackageRecord {
                path: package_path,
                name: body.name,
                version: body.version,
                size_bytes,
                modified_unix_ms,
            },
            false,
        ))
    })
}

fn expand_definition_path(
    configured_path: &str,
    environment: &WindowsEnvironment,
) -> Option<PathBuf> {
    if let Some(remainder) = configured_path.strip_prefix('%') {
        let variable_end = remainder.find('%')?;
        let variable_name = remainder[..variable_end].to_ascii_uppercase();
        let variable_value = environment.variables.get(&variable_name)?;
        let mut path = PathBuf::from(variable_value);
        let suffix = remainder[variable_end + 1..].trim_start_matches(['\\', '/']);
        if !suffix.is_empty() {
            path.push(suffix);
        }
        Some(path)
    } else {
        Some(PathBuf::from(configured_path))
    }
}

fn windows_path_key(path: &Path) -> String {
    path.as_os_str().to_string_lossy().to_lowercase()
}

fn path_string(path: &Path) -> String {
    path.as_os_str().to_string_lossy().into_owned()
}
