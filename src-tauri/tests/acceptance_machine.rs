use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime},
};

use agent_show::{AgentPresence, SnapshotRepository, run_windows_quick_discovery};
use rusqlite::Connection;

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileSignature {
    length: u64,
    modified: Option<SystemTime>,
    readonly: bool,
}

#[test]
#[ignore = "explicit acceptance-machine production smoke"]
fn current_windows_machine_matches_the_quick_discovery_baseline() {
    let temp = tempfile::tempdir().expect("create isolated acceptance database");
    let database_path = temp.path().join("snapshot.db");

    let first_wall_start = Instant::now();
    run_windows_quick_discovery(&database_path).expect("first production quick discovery");
    let first_wall_ms = first_wall_start.elapsed().as_millis();
    let first = SnapshotRepository::open(&database_path)
        .expect("open first snapshot")
        .get_snapshot()
        .expect("query first snapshot");
    let target_paths = discovered_target_paths(&database_path, &first);
    let before = signatures(&target_paths);

    let second_wall_start = Instant::now();
    run_windows_quick_discovery(&database_path).expect("incremental production quick discovery");
    let second_wall_ms = second_wall_start.elapsed().as_millis();
    let second = SnapshotRepository::open(&database_path)
        .expect("open second snapshot")
        .get_snapshot()
        .expect("query second snapshot");
    let after = signatures(&target_paths);

    println!(
        "first_wall_ms={first_wall_ms}, second_wall_ms={second_wall_ms}\n{}",
        serde_json::to_string_pretty(&second).expect("serialize sanitized snapshot")
    );

    let states: BTreeMap<_, _> = second
        .agents
        .iter()
        .map(|agent| (agent.id.as_str(), agent.presence))
        .collect();
    assert_eq!(states.get("claude-code"), Some(&AgentPresence::ConfigOnly));
    assert_eq!(states.get("codex"), Some(&AgentPresence::CommandAvailable));
    assert_eq!(
        states.get("kimi-cli"),
        Some(&AgentPresence::CommandAvailable)
    );
    assert_eq!(states.get("opencode"), Some(&AgentPresence::NotFound));
    assert!(first.duration_ms <= 3_000);
    assert!(second.duration_ms <= 3_000);
    assert!(first_wall_ms <= 3_000);
    assert!(second_wall_ms <= 3_000);
    assert_eq!(
        before, after,
        "quick discovery must not modify target metadata"
    );
}

fn discovered_target_paths(
    database_path: &Path,
    snapshot: &agent_show::ScanSnapshotDto,
) -> Vec<PathBuf> {
    let mut paths: Vec<_> = snapshot
        .agents
        .iter()
        .flat_map(|agent| agent.evidence.iter())
        .map(|evidence| PathBuf::from(&evidence.path))
        .collect();
    let connection = Connection::open(database_path).expect("open cache metadata");
    let mut statement = connection
        .prepare("SELECT path FROM discovery_file_cache ORDER BY path")
        .expect("prepare cache query");
    paths.extend(
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query cache paths")
            .map(|path| PathBuf::from(path.expect("cache path"))),
    );
    paths.sort_by_key(|path| path.as_os_str().to_string_lossy().to_lowercase());
    paths.dedup_by(|left, right| {
        left.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&right.as_os_str().to_string_lossy())
    });
    paths
}

fn signatures(paths: &[PathBuf]) -> BTreeMap<String, FileSignature> {
    paths
        .iter()
        .map(|path| {
            let metadata = fs::metadata(path).expect("discovered path remains readable");
            (
                path.as_os_str().to_string_lossy().into_owned(),
                FileSignature {
                    length: metadata.len(),
                    modified: metadata.modified().ok(),
                    readonly: metadata.permissions().readonly(),
                },
            )
        })
        .collect()
}
