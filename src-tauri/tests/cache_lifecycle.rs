use std::fs;

use agent_show::{
    AgentPresence, AgentShowError, DiscoveryEvidence, EvidenceKind, SnapshotRepository,
    clear_snapshot_cache,
    deep::{DeepScanController, DeepScanLifecycleError},
    run_fixture_discovery,
};
use rusqlite::Connection;

#[test]
fn clear_cache_is_atomic_keeps_targets_untouched_and_allows_rebuild() {
    let fixture = tempfile::tempdir().expect("fixture");
    let database_path = fixture.path().join("snapshot.db");
    let target = fixture.path().join("agent-config.json");
    fs::write(&target, b"target content must not change").expect("target");
    let before = fs::read(&target).expect("before");
    let evidence = vec![DiscoveryEvidence::new(
        "claude-code",
        EvidenceKind::ConfigDirectory,
        target.as_os_str().to_string_lossy(),
        "controlled evidence",
    )];
    run_fixture_discovery(&database_path, "2026-07-29T00:00:00Z", evidence.clone())
        .expect("seed snapshot");

    let connection = Connection::open(&database_path).expect("open");
    connection
        .execute(
            "INSERT INTO discovery_file_cache
             (path, size_bytes, modified_unix_ms, package_name, version)
             VALUES ('C:\\cache\\package.json', 1, 2, 'fixture', '1.0.0')",
            [],
        )
        .expect("package cache");
    connection
        .execute(
            "INSERT INTO skill_file_cache
             (manifest_path, size_bytes, modified_unix_ms, name, description,
              fingerprint, validity, validity_detail)
             VALUES ('C:\\cache\\SKILL.md', 1, 2, 'fixture', NULL, NULL, 'valid', '')",
            [],
        )
        .expect("skill cache");
    connection
        .execute(
            "INSERT INTO mcp_config_cache
             (agent_id, config_path, scope, project_root, size_bytes, modified_unix_ms,
              servers_json, finding_validity, finding_detail)
             VALUES ('codex', 'C:\\cache\\config.toml', 'user', '', 1, 2, '[]', NULL, NULL)",
            [],
        )
        .expect("mcp cache");
    drop(connection);

    clear_snapshot_cache(&database_path, &DeepScanController::default()).expect("clear");

    let repository = SnapshotRepository::open(&database_path).expect("repository");
    let cleared = repository.get_snapshot().expect("cleared snapshot");
    assert_eq!(cleared.source, "cached");
    assert_eq!(cleared.agents.len(), 4);
    assert!(
        cleared
            .agents
            .iter()
            .all(|agent| agent.presence == AgentPresence::NotFound)
    );
    assert!(
        repository
            .get_skill_inventory()
            .expect("skills")
            .assets
            .is_empty()
    );
    assert!(
        repository
            .get_mcp_inventory()
            .expect("mcp")
            .assets
            .is_empty()
    );
    assert_eq!(fs::read(&target).expect("after"), before);

    let connection = Connection::open(&database_path).expect("reopen");
    for table in [
        "discovery_evidence",
        "runtime_installations",
        "discovery_file_cache",
        "skill_assets",
        "skill_occurrences",
        "skill_file_cache",
        "mcp_assets",
        "mcp_occurrences",
        "mcp_config_cache",
    ] {
        let count: u64 = connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count");
        assert_eq!(count, 0, "{table} should be empty");
    }
    drop(connection);

    run_fixture_discovery(&database_path, "2026-07-29T00:01:00Z", evidence).expect("rebuild");
    let rebuilt = SnapshotRepository::open(&database_path)
        .expect("rebuilt repository")
        .get_snapshot()
        .expect("rebuilt snapshot");
    assert_eq!(
        rebuilt
            .agents
            .iter()
            .find(|agent| agent.id == "claude-code")
            .map(|agent| agent.presence),
        Some(AgentPresence::ConfigOnly)
    );
}

#[test]
fn active_deep_scan_rejects_cache_clear_and_preserves_snapshot() {
    let fixture = tempfile::tempdir().expect("fixture");
    let database_path = fixture.path().join("snapshot.db");
    run_fixture_discovery(&database_path, "2026-07-29T00:00:00Z", Vec::new()).expect("seed");
    let controller = DeepScanController::default();
    let _active = controller.begin().expect("active scan");

    let error = clear_snapshot_cache(&database_path, &controller).expect_err("must reject");
    assert!(matches!(
        error,
        AgentShowError::DeepScanLifecycle(DeepScanLifecycleError::AlreadyRunning)
    ));
    assert_eq!(
        SnapshotRepository::open(&database_path)
            .expect("repository")
            .get_snapshot()
            .expect("snapshot")
            .scanned_at,
        "2026-07-29T00:00:00Z"
    );
}

#[test]
fn legacy_schema_is_migrated_before_cache_clear() {
    let fixture = tempfile::tempdir().expect("fixture");
    let database_path = fixture.path().join("legacy.db");
    let connection = Connection::open(&database_path).expect("legacy");
    connection
        .execute_batch(
            "CREATE TABLE scan_metadata (
               id INTEGER PRIMARY KEY,
               scanned_at TEXT NOT NULL,
               source TEXT NOT NULL
             );
             INSERT INTO scan_metadata (id, scanned_at, source)
             VALUES (1, '2026-01-01T00:00:00Z', 'cached');",
        )
        .expect("legacy schema");
    drop(connection);

    clear_snapshot_cache(&database_path, &DeepScanController::default()).expect("clear");
    let snapshot = SnapshotRepository::open(&database_path)
        .expect("repository")
        .get_snapshot()
        .expect("snapshot");
    assert_eq!(snapshot.agents.len(), 4);
    assert_eq!(snapshot.duration_ms, 0);
}
