//! Bounded, read-only traversal for user-initiated deep discovery.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use serde::Serialize;
use thiserror::Error;

use crate::AgentDefinitionCatalog;

pub const MAX_DEEP_DISCOVERY_WORKERS: usize = 4;
const DIRECTORY_BATCH_SIZE: usize = 64;

const DEFAULT_EXCLUDED_DIRECTORIES: &[&str] = &[
    ".git",
    ".svn",
    "node_modules",
    "target",
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "$recycle.bin",
    "system volume information",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeepDiscoveryPhase {
    Scanning,
    Consolidating,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepDiscoveryProgress {
    pub roots: Vec<String>,
    pub processed_count: u64,
    pub candidate_count: u64,
    pub phase: DeepDiscoveryPhase,
    pub finished: bool,
    pub cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeepCandidate {
    pub agent_id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeepTraversalResult {
    pub roots: Vec<PathBuf>,
    pub candidates: Vec<DeepCandidate>,
    pub project_roots: Vec<PathBuf>,
    pub processed_count: u64,
    pub max_active_workers: usize,
    pub skipped_roots: Vec<PathBuf>,
    pub cancelled: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeepDiscoveryError {
    #[error("至少需要一个深度发现根目录")]
    EmptyRoots,
    #[error("深度发现根目录均不可读或已被排除")]
    NoReadableRoots,
}

#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

#[derive(Debug, Clone, Default)]
pub struct DeepScanController {
    active: Arc<Mutex<Option<CancellationToken>>>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeepScanLifecycleError {
    #[error("深度发现正在运行")]
    AlreadyRunning,
}

impl DeepScanController {
    pub fn begin(&self) -> Result<CancellationToken, DeepScanLifecycleError> {
        let mut active = self.active.lock().expect("deep scan controller lock");
        if active.is_some() {
            return Err(DeepScanLifecycleError::AlreadyRunning);
        }
        let token = CancellationToken::default();
        *active = Some(token.clone());
        Ok(token)
    }

    pub fn cancel(&self) -> bool {
        let active = self.active.lock().expect("deep scan controller lock");
        if let Some(token) = active.as_ref() {
            token.cancel();
            true
        } else {
            false
        }
    }

    pub fn finish(&self) {
        *self.active.lock().expect("deep scan controller lock") = None;
    }

    pub fn is_active(&self) -> bool {
        self.active
            .lock()
            .expect("deep scan controller lock")
            .is_some()
    }
}

pub fn traverse_deep_roots(
    catalog: &AgentDefinitionCatalog,
    roots: Vec<PathBuf>,
    cancellation: &CancellationToken,
    mut on_progress: impl FnMut(DeepDiscoveryProgress),
) -> Result<DeepTraversalResult, DeepDiscoveryError> {
    let roots = normalize_roots(roots);
    if roots.is_empty() {
        return Err(DeepDiscoveryError::EmptyRoots);
    }

    let root_labels = roots
        .iter()
        .map(|root| path_string(root))
        .collect::<Vec<_>>();
    let candidate_names = candidate_names(catalog);
    let project_markers = project_markers(catalog);
    let mut queue = VecDeque::new();
    let mut skipped_roots = Vec::new();
    for root in &roots {
        if is_excluded_directory(root) || !is_safe_directory(root) {
            skipped_roots.push(root.clone());
        } else {
            queue.push_back(root.clone());
        }
    }

    if queue.is_empty() {
        return Err(DeepDiscoveryError::NoReadableRoots);
    }

    let mut candidates = Vec::new();
    let mut project_roots = Vec::new();
    let mut processed_count = 0_u64;
    let maximum_active = Arc::new(AtomicUsize::new(0));
    emit_progress(
        &mut on_progress,
        &root_labels,
        processed_count,
        candidates.len(),
        DeepDiscoveryPhase::Scanning,
    );

    while !queue.is_empty() && !cancellation.is_cancelled() {
        let batch = (0..DIRECTORY_BATCH_SIZE)
            .filter_map(|_| queue.pop_front())
            .collect::<Vec<_>>();
        let outcomes = Arc::new(Mutex::new(Vec::with_capacity(batch.len())));
        let next_index = AtomicUsize::new(0);
        let active = AtomicUsize::new(0);
        let worker_count = MAX_DEEP_DISCOVERY_WORKERS.min(batch.len());

        std::thread::scope(|scope| {
            for _ in 0..worker_count {
                let outcomes = Arc::clone(&outcomes);
                let maximum_active = Arc::clone(&maximum_active);
                let batch = &batch;
                let candidate_names = &candidate_names;
                let project_markers = &project_markers;
                let cancellation = cancellation.clone();
                let next_index = &next_index;
                let active = &active;
                scope.spawn(move || {
                    let current = active.fetch_add(1, Ordering::AcqRel) + 1;
                    maximum_active.fetch_max(current, Ordering::AcqRel);
                    loop {
                        if cancellation.is_cancelled() {
                            break;
                        }
                        let index = next_index.fetch_add(1, Ordering::AcqRel);
                        let Some(directory) = batch.get(index) else {
                            break;
                        };
                        let outcome = inspect_directory(
                            directory,
                            candidate_names,
                            project_markers,
                            &cancellation,
                        );
                        outcomes.lock().expect("deep outcomes lock").push(outcome);
                    }
                    active.fetch_sub(1, Ordering::AcqRel);
                });
            }
        });

        for outcome in Arc::into_inner(outcomes)
            .expect("all scoped worker references released")
            .into_inner()
            .expect("deep outcomes lock")
        {
            processed_count = processed_count.saturating_add(outcome.processed_count);
            candidates.extend(outcome.candidates);
            project_roots.extend(outcome.project_roots);
            queue.extend(outcome.directories);
        }
        emit_progress(
            &mut on_progress,
            &root_labels,
            processed_count,
            candidates.len(),
            DeepDiscoveryPhase::Scanning,
        );
    }

    candidates.sort_by(|left, right| {
        left.path
            .to_string_lossy()
            .to_lowercase()
            .cmp(&right.path.to_string_lossy().to_lowercase())
            .then_with(|| left.agent_id.cmp(&right.agent_id))
    });
    candidates.dedup_by(|left, right| {
        left.agent_id == right.agent_id && path_key(&left.path) == path_key(&right.path)
    });
    project_roots.sort_by_key(|path| path_key(path));
    project_roots.dedup_by(|left, right| path_key(left) == path_key(right));
    let cancelled = cancellation.is_cancelled();
    emit_progress(
        &mut on_progress,
        &root_labels,
        processed_count,
        candidates.len(),
        if cancelled {
            DeepDiscoveryPhase::Cancelled
        } else {
            DeepDiscoveryPhase::Completed
        },
    );

    Ok(DeepTraversalResult {
        roots,
        candidates,
        project_roots,
        processed_count,
        max_active_workers: maximum_active.load(Ordering::Acquire),
        skipped_roots,
        cancelled,
    })
}

struct DirectoryOutcome {
    processed_count: u64,
    candidates: Vec<DeepCandidate>,
    project_roots: Vec<PathBuf>,
    directories: Vec<PathBuf>,
}

fn inspect_directory(
    directory: &Path,
    candidate_names: &HashMap<String, Vec<String>>,
    project_markers: &HashSet<String>,
    cancellation: &CancellationToken,
) -> DirectoryOutcome {
    let mut outcome = DirectoryOutcome {
        processed_count: 0,
        candidates: Vec::new(),
        project_roots: Vec::new(),
        directories: Vec::new(),
    };
    let Ok(entries) = fs::read_dir(directory) else {
        return outcome;
    };
    for entry in entries.flatten() {
        if cancellation.is_cancelled() {
            break;
        }
        outcome.processed_count = outcome.processed_count.saturating_add(1);
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_symlink() || is_windows_reparse_point(&entry) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if project_markers.contains(&name) {
            outcome.project_roots.push(directory.to_path_buf());
        }
        if file_type.is_dir() {
            if !is_excluded_directory(&path) {
                outcome.directories.push(path);
            }
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        if let Some(agent_ids) = candidate_names.get(&name) {
            outcome
                .candidates
                .extend(agent_ids.iter().map(|agent_id| DeepCandidate {
                    agent_id: agent_id.clone(),
                    path: path.clone(),
                }));
        }
    }
    outcome
}

fn project_markers(catalog: &AgentDefinitionCatalog) -> HashSet<String> {
    let mut markers = HashSet::new();
    for definition in catalog.agents() {
        for location in definition
            .skill_locations
            .iter()
            .chain(&definition.mcp_config_locations)
        {
            if !matches!(location.scope, crate::AssetScopeDefinition::Project) {
                continue;
            }
            let marker = location
                .path
                .split(['\\', '/'])
                .find(|component| !component.is_empty());
            if let Some(marker) = marker {
                markers.insert(marker.to_ascii_lowercase());
            }
        }
    }
    markers
}

fn normalize_roots(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    roots
        .into_iter()
        .filter(|root| !root.as_os_str().is_empty())
        .filter(|root| seen.insert(path_key(root)))
        .collect()
}

fn candidate_names(catalog: &AgentDefinitionCatalog) -> HashMap<String, Vec<String>> {
    let mut names = HashMap::<String, Vec<String>>::new();
    for definition in catalog.agents() {
        for candidate in &definition.command_candidates {
            names
                .entry(candidate.to_ascii_lowercase())
                .or_default()
                .push(definition.id.clone());
        }
    }
    names
}

fn is_excluded_directory(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            DEFAULT_EXCLUDED_DIRECTORIES
                .iter()
                .any(|excluded| name.eq_ignore_ascii_case(excluded))
        })
}

fn is_safe_directory(path: &Path) -> bool {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return false;
    };
    metadata.is_dir() && !metadata.file_type().is_symlink() && !is_metadata_reparse_point(&metadata)
}

#[cfg(windows)]
fn is_windows_reparse_point(entry: &fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    entry
        .metadata()
        .is_ok_and(|metadata| metadata.file_attributes() & 0x400 != 0)
}

#[cfg(not(windows))]
fn is_windows_reparse_point(_entry: &fs::DirEntry) -> bool {
    false
}

#[cfg(windows)]
fn is_metadata_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_metadata_reparse_point(_metadata: &fs::Metadata) -> bool {
    false
}

fn emit_progress(
    on_progress: &mut impl FnMut(DeepDiscoveryProgress),
    roots: &[String],
    processed_count: u64,
    candidate_count: usize,
    phase: DeepDiscoveryPhase,
) {
    let finished = matches!(
        phase,
        DeepDiscoveryPhase::Completed | DeepDiscoveryPhase::Cancelled | DeepDiscoveryPhase::Failed
    );
    on_progress(DeepDiscoveryProgress {
        roots: roots.to_vec(),
        processed_count,
        candidate_count: u64::try_from(candidate_count).unwrap_or(u64::MAX),
        phase,
        finished,
        cancelled: phase == DeepDiscoveryPhase::Cancelled,
    });
}

fn path_key(path: &Path) -> String {
    path.as_os_str()
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn path_string(path: &Path) -> String {
    path.as_os_str().to_string_lossy().into_owned()
}
