//! Read-only Skill discovery.
//!
//! Skill manifests are read only to derive bounded metadata and a stable
//! fingerprint. Their full contents never cross this module's discovery
//! boundary.

use std::{
    collections::{HashMap, HashSet},
    env,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::{AgentDefinitionCatalog, AssetScopeDefinition};

const MAX_SKILL_MANIFEST_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillPreviewError {
    #[error("Skill 预览路径已越出所选发现实例")]
    OutsideOccurrence,
    #[error("Skill 预览文件无法读取")]
    Unreadable,
    #[error("Skill 预览文件超过 1 MiB 上限")]
    TooLarge,
    #[error("Skill 预览文件不是有效 UTF-8")]
    InvalidEncoding,
    #[error("Skill 文件自扫描后已发生变化，请刷新后重试")]
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AssetScope {
    User,
    Project,
}

impl AssetScope {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Project => "project",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StaticValidity {
    Valid,
    Warning,
    Invalid,
    Unknown,
}

impl StaticValidity {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Warning => "warning",
            Self::Invalid => "invalid",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillOccurrence {
    pub agent_id: String,
    pub name: String,
    pub description: Option<String>,
    pub source_path: String,
    pub manifest_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub fingerprint: Option<String>,
    pub validity: StaticValidity,
    pub validity_detail: String,
    pub size_bytes: u64,
    pub modified_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillManifestCacheEntry {
    pub manifest_path: String,
    pub size_bytes: u64,
    pub modified_unix_ms: u64,
    pub name: String,
    pub description: Option<String>,
    pub fingerprint: Option<String>,
    pub validity: StaticValidity,
    pub validity_detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDiscoveryResult {
    pub occurrences: Vec<SkillOccurrence>,
    pub manifest_cache: Vec<SkillManifestCacheEntry>,
    pub reused_manifests: usize,
}

#[derive(Debug, Clone)]
pub struct SkillDiscoveryEnvironment {
    variables: HashMap<String, OsString>,
    project_roots: Vec<PathBuf>,
}

impl SkillDiscoveryEnvironment {
    pub fn current_user_only() -> Self {
        Self::current_with_projects(Vec::new())
    }

    pub fn current_with_projects(project_roots: Vec<PathBuf>) -> Self {
        Self {
            variables: env::vars_os()
                .filter_map(|(name, value)| {
                    name.to_str().map(|name| (name.to_ascii_uppercase(), value))
                })
                .collect(),
            project_roots,
        }
    }

    pub fn from_parts(
        variables: impl IntoIterator<Item = (String, OsString)>,
        project_roots: Vec<PathBuf>,
    ) -> Self {
        Self {
            variables: variables
                .into_iter()
                .map(|(name, value)| (name.to_ascii_uppercase(), value))
                .collect(),
            project_roots,
        }
    }
}

pub fn discover_skill_occurrences(
    catalog: &AgentDefinitionCatalog,
    environment: &SkillDiscoveryEnvironment,
) -> Vec<SkillOccurrence> {
    discover_skill_occurrences_incremental(catalog, environment, &[]).occurrences
}

pub fn discover_skill_occurrences_incremental(
    catalog: &AgentDefinitionCatalog,
    environment: &SkillDiscoveryEnvironment,
    cached_manifests: &[SkillManifestCacheEntry],
) -> SkillDiscoveryResult {
    let mut occurrences = Vec::new();
    let mut seen = HashSet::new();
    let cached_by_path: HashMap<_, _> = cached_manifests
        .iter()
        .map(|entry| (path_key(Path::new(&entry.manifest_path)), entry))
        .collect();
    let mut reused_manifests = 0;

    for definition in catalog.agents() {
        for location in &definition.skill_locations {
            let scope = match location.scope {
                AssetScopeDefinition::User => AssetScope::User,
                AssetScopeDefinition::Project => AssetScope::Project,
            };
            let roots = resolve_location_roots(location.path.as_str(), scope, environment);
            for (location_root, project_root) in roots {
                let mut collector = LocationCollector {
                    cached_by_path: &cached_by_path,
                    reused_manifests: &mut reused_manifests,
                    seen: &mut seen,
                    occurrences: &mut occurrences,
                };
                discover_location(
                    &definition.id,
                    scope,
                    project_root.as_deref(),
                    &location_root,
                    &mut collector,
                );
            }
        }
    }

    let mut manifest_cache = occurrences
        .iter()
        .map(SkillManifestCacheEntry::from)
        .collect::<Vec<_>>();
    manifest_cache.sort_by(|left, right| {
        path_key(Path::new(&left.manifest_path)).cmp(&path_key(Path::new(&right.manifest_path)))
    });
    manifest_cache.dedup_by(|left, right| {
        path_key(Path::new(&left.manifest_path)) == path_key(Path::new(&right.manifest_path))
    });
    SkillDiscoveryResult {
        occurrences,
        manifest_cache,
        reused_manifests,
    }
}

impl From<&SkillOccurrence> for SkillManifestCacheEntry {
    fn from(occurrence: &SkillOccurrence) -> Self {
        Self {
            manifest_path: occurrence.manifest_path.clone(),
            size_bytes: occurrence.size_bytes,
            modified_unix_ms: occurrence.modified_unix_ms,
            name: occurrence.name.clone(),
            description: occurrence.description.clone(),
            fingerprint: occurrence.fingerprint.clone(),
            validity: occurrence.validity,
            validity_detail: occurrence.validity_detail.clone(),
        }
    }
}

pub fn read_skill_preview(
    source_path: &Path,
    manifest_path: &Path,
    expected_fingerprint: Option<&str>,
) -> Result<String, SkillPreviewError> {
    let canonical_source =
        fs::canonicalize(source_path).map_err(|_| SkillPreviewError::Unreadable)?;
    let canonical_manifest =
        fs::canonicalize(manifest_path).map_err(|_| SkillPreviewError::Unreadable)?;
    if canonical_manifest.file_name() != Some(OsStr::new("SKILL.md"))
        || canonical_manifest.parent() != Some(canonical_source.as_path())
    {
        return Err(SkillPreviewError::OutsideOccurrence);
    }
    let metadata = fs::metadata(&canonical_manifest).map_err(|_| SkillPreviewError::Unreadable)?;
    if !metadata.is_file() {
        return Err(SkillPreviewError::Unreadable);
    }
    if metadata.len() > MAX_SKILL_MANIFEST_BYTES {
        return Err(SkillPreviewError::TooLarge);
    }
    let bytes = fs::read(&canonical_manifest).map_err(|_| SkillPreviewError::Unreadable)?;
    if bytes.len() as u64 > MAX_SKILL_MANIFEST_BYTES {
        return Err(SkillPreviewError::TooLarge);
    }
    if expected_fingerprint
        .is_none_or(|expected| format!("{:x}", Sha256::digest(&bytes)) != expected)
    {
        return Err(SkillPreviewError::Stale);
    }
    String::from_utf8(bytes).map_err(|_| SkillPreviewError::InvalidEncoding)
}

fn resolve_location_roots(
    configured_path: &str,
    scope: AssetScope,
    environment: &SkillDiscoveryEnvironment,
) -> Vec<(PathBuf, Option<PathBuf>)> {
    match scope {
        AssetScope::User => expand_user_path(configured_path, &environment.variables)
            .into_iter()
            .map(|path| (path, None))
            .collect(),
        AssetScope::Project => environment
            .project_roots
            .iter()
            .map(|project_root| {
                (
                    append_definition_path(project_root.to_owned(), configured_path),
                    Some(project_root.to_owned()),
                )
            })
            .collect(),
    }
}

fn expand_user_path(
    configured_path: &str,
    variables: &HashMap<String, OsString>,
) -> Option<PathBuf> {
    if let Some(remainder) = configured_path.strip_prefix('%') {
        let variable_end = remainder.find('%')?;
        let variable_name = remainder[..variable_end].to_ascii_uppercase();
        let base = PathBuf::from(variables.get(&variable_name)?);
        Some(append_definition_path(base, &remainder[variable_end + 1..]))
    } else {
        Some(append_definition_path(PathBuf::new(), configured_path))
    }
}

fn append_definition_path(mut base: PathBuf, suffix: &str) -> PathBuf {
    for component in suffix.split(['\\', '/']).filter(|part| !part.is_empty()) {
        base.push(component);
    }
    base
}

struct LocationCollector<'a> {
    cached_by_path: &'a HashMap<String, &'a SkillManifestCacheEntry>,
    reused_manifests: &'a mut usize,
    seen: &'a mut HashSet<String>,
    occurrences: &'a mut Vec<SkillOccurrence>,
}

fn discover_location(
    agent_id: &str,
    scope: AssetScope,
    project_root: Option<&Path>,
    location_root: &Path,
    collector: &mut LocationCollector<'_>,
) {
    let Ok(entries) = fs::read_dir(location_root) else {
        return;
    };

    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(|entry| path_key(&entry.path()));
    for entry in entries {
        let skill_directory = entry.path();
        let Ok(directory_metadata) = fs::symlink_metadata(&skill_directory) else {
            continue;
        };
        if !directory_metadata.is_dir() || directory_metadata.file_type().is_symlink() {
            continue;
        }

        let manifest_path = skill_directory.join("SKILL.md");
        let Ok(manifest_metadata) = fs::symlink_metadata(&manifest_path) else {
            continue;
        };
        if !manifest_metadata.is_file() || manifest_metadata.file_type().is_symlink() {
            continue;
        }

        let occurrence_key = format!(
            "{}|{}|{}",
            agent_id,
            scope.as_str(),
            path_key(&manifest_path)
        );
        if !collector.seen.insert(occurrence_key) {
            continue;
        }

        if let Some(cached) = collector.cached_by_path.get(&path_key(&manifest_path))
            && cached.size_bytes == manifest_metadata.len()
            && cached.modified_unix_ms == modified_unix_ms(&manifest_metadata)
        {
            *collector.reused_manifests += 1;
            collector.occurrences.push(SkillOccurrence {
                agent_id: agent_id.to_owned(),
                name: cached.name.clone(),
                description: cached.description.clone(),
                source_path: path_string(&skill_directory),
                manifest_path: path_string(&manifest_path),
                scope,
                project_root: project_root.map(path_string),
                fingerprint: cached.fingerprint.clone(),
                validity: cached.validity,
                validity_detail: cached.validity_detail.clone(),
                size_bytes: cached.size_bytes,
                modified_unix_ms: cached.modified_unix_ms,
            });
        } else {
            collector.occurrences.push(analyze_manifest(
                agent_id,
                scope,
                project_root,
                &skill_directory,
                &manifest_path,
                &manifest_metadata,
            ));
        }
    }
}

fn analyze_manifest(
    agent_id: &str,
    scope: AssetScope,
    project_root: Option<&Path>,
    skill_directory: &Path,
    manifest_path: &Path,
    metadata: &fs::Metadata,
) -> SkillOccurrence {
    let directory_name = skill_directory
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("Unnamed Skill")
        .to_owned();
    let size_bytes = metadata.len();
    let modified_unix_ms = modified_unix_ms(metadata);
    let base = |name: String,
                description: Option<String>,
                fingerprint: Option<String>,
                validity: StaticValidity,
                validity_detail: &str| SkillOccurrence {
        agent_id: agent_id.to_owned(),
        name,
        description,
        source_path: path_string(skill_directory),
        manifest_path: path_string(manifest_path),
        scope,
        project_root: project_root.map(path_string),
        fingerprint,
        validity,
        validity_detail: validity_detail.to_owned(),
        size_bytes,
        modified_unix_ms,
    };

    if size_bytes > MAX_SKILL_MANIFEST_BYTES {
        return base(
            directory_name,
            None,
            None,
            StaticValidity::Invalid,
            "SKILL.md 超过 1 MiB 读取上限",
        );
    }

    let Ok(bytes) = fs::read(manifest_path) else {
        return base(
            directory_name,
            None,
            None,
            StaticValidity::Unknown,
            "SKILL.md 无法读取",
        );
    };
    if bytes.len() as u64 != size_bytes {
        return base(
            directory_name,
            None,
            None,
            StaticValidity::Unknown,
            "SKILL.md 在扫描期间发生变化",
        );
    }
    let fingerprint = Some(format!("{:x}", Sha256::digest(&bytes)));
    let Ok(body) = std::str::from_utf8(&bytes) else {
        return base(
            directory_name,
            None,
            fingerprint,
            StaticValidity::Invalid,
            "SKILL.md 不是有效 UTF-8",
        );
    };
    let metadata = parse_frontmatter(body);
    let has_complete_metadata = metadata.has_frontmatter
        && metadata
            .name
            .as_ref()
            .is_some_and(|value| !value.is_empty())
        && metadata
            .description
            .as_ref()
            .is_some_and(|value| !value.is_empty());
    let name = metadata
        .name
        .filter(|value| !value.is_empty())
        .unwrap_or(directory_name);
    match metadata.description.filter(|value| !value.is_empty()) {
        Some(description) if has_complete_metadata => base(
            name,
            Some(description),
            fingerprint,
            StaticValidity::Valid,
            "SKILL.md 元数据可解析",
        ),
        description => base(
            name,
            description,
            fingerprint,
            StaticValidity::Warning,
            "SKILL.md 缺少完整的 name/description frontmatter",
        ),
    }
}

#[derive(Default)]
struct SkillFrontmatter {
    has_frontmatter: bool,
    name: Option<String>,
    description: Option<String>,
}

fn parse_frontmatter(body: &str) -> SkillFrontmatter {
    let mut lines = body.lines();
    if lines.next().map(str::trim) != Some("---") {
        return SkillFrontmatter::default();
    }
    let mut metadata = SkillFrontmatter {
        has_frontmatter: true,
        ..SkillFrontmatter::default()
    };
    for line in lines {
        let line = line.trim();
        if line == "---" {
            return metadata;
        }
        if let Some((key, value)) = line.split_once(':') {
            let value = value.trim().trim_matches(['\'', '"']).to_owned();
            match key.trim() {
                "name" => metadata.name = Some(value),
                "description" => metadata.description = Some(value),
                _ => {}
            }
        }
    }
    SkillFrontmatter::default()
}

fn modified_unix_ms(metadata: &fs::Metadata) -> u64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_millis() as u64)
}

fn path_key(path: &Path) -> String {
    path.as_os_str().to_string_lossy().to_lowercase()
}

fn path_string(path: &Path) -> String {
    path.as_os_str().to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_manifest_is_unknown_when_analyzed() {
        let temp = tempfile::tempdir().expect("temp root");
        let manifest = temp.path().join("SKILL.md");
        let metadata = fs::metadata(temp.path()).expect("directory metadata");

        let occurrence = analyze_manifest(
            "codex",
            AssetScope::User,
            None,
            temp.path(),
            &manifest,
            &metadata,
        );

        assert_eq!(occurrence.validity, StaticValidity::Unknown);
    }
}
