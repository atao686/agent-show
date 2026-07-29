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
    let skill_inventory = SnapshotRepository::open(&database_path)
        .expect("open skill inventory")
        .get_skill_inventory()
        .expect("query sanitized Skill inventory");
    let mcp_inventory = SnapshotRepository::open(&database_path)
        .expect("open MCP inventory")
        .get_mcp_inventory()
        .expect("query sanitized MCP inventory");
    let after = signatures(&target_paths);
    let skill_occurrence_count: usize = skill_inventory
        .assets
        .iter()
        .map(|asset| asset.occurrences.len())
        .sum();
    let skill_conflict_count = skill_inventory
        .assets
        .iter()
        .filter(|asset| asset.has_name_conflict)
        .count();
    let mcp_occurrence_count: usize = mcp_inventory
        .assets
        .iter()
        .map(|asset| asset.occurrences.len())
        .sum();
    let mcp_conflict_count = mcp_inventory
        .assets
        .iter()
        .filter(|asset| asset.has_name_conflict)
        .count();

    println!(
        "first_wall_ms={first_wall_ms}, second_wall_ms={second_wall_ms}, \
         skill_assets={}, skill_occurrences={skill_occurrence_count}, \
         skill_conflicted_assets={skill_conflict_count}, \
         mcp_assets={}, mcp_occurrences={mcp_occurrence_count}, \
         mcp_conflicted_assets={mcp_conflict_count}, mcp_findings={}\n{}",
        skill_inventory.assets.len(),
        mcp_inventory.assets.len(),
        mcp_inventory.findings.len(),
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
    let mut skill_statement = connection
        .prepare("SELECT manifest_path FROM skill_file_cache ORDER BY manifest_path")
        .expect("prepare Skill cache query");
    paths.extend(
        skill_statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query Skill cache paths")
            .map(|path| PathBuf::from(path.expect("Skill cache path"))),
    );
    let mut mcp_statement = connection
        .prepare("SELECT DISTINCT config_path FROM mcp_config_cache ORDER BY config_path")
        .expect("prepare MCP cache query");
    paths.extend(
        mcp_statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("query MCP cache paths")
            .map(|path| PathBuf::from(path.expect("MCP cache path"))),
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
