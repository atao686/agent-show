use std::{ffi::OsString, fs};

use agent_show::{
    AgentPresence, DeepDiscoveryCompletion, DeepDiscoveryEnvironment, SnapshotRepository,
    deep::{CancellationToken, DeepDiscoveryPhase},
    run_deep_discovery_with_environment, run_fixture_discovery,
    windows::WindowsEnvironment,
};
use rusqlite::Connection;

#[test]
fn completed_deep_discovery_persists_candidates_and_project_assets_atomically() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path().join("project");
    let database = fixture.path().join("snapshot.db");
    let candidate = root.join("portable").join("opencode.exe");
    let skill = root.join(".agents").join("skills").join("deep-review");
    let mcp_config = root.join(".codex").join("config.toml");
    fs::create_dir_all(candidate.parent().expect("candidate parent")).expect("candidate parent");
    fs::create_dir_all(&skill).expect("skill");
    fs::create_dir_all(mcp_config.parent().expect("mcp parent")).expect("mcp parent");
    fs::write(&candidate, b"DEEP_SECRET_BODY_MUST_NOT_PERSIST").expect("candidate");
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: deep-review\ndescription: Project fixture\n---\nPRIVATE_BODY_CANARY",
    )
    .expect("skill");
    fs::write(
        &mcp_config,
        "[mcp_servers.deep_fixture]\ncommand = \"node\"\nargs = [\"server.js\"]\n",
    )
    .expect("mcp");
    let progress = std::sync::Mutex::new(Vec::new());

    let completion = run_deep_discovery_with_environment(
        &database,
        vec![root.clone()],
        &CancellationToken::default(),
        &isolated_environment(),
        |item| progress.lock().expect("progress").push(item),
    )
    .expect("deep discovery");

    assert_eq!(completion, DeepDiscoveryCompletion::Completed);
    let repository = SnapshotRepository::open(&database).expect("repository");
    let snapshot = repository.get_snapshot().expect("snapshot");
    assert_eq!(snapshot.source, "deep-discovery");
    let opencode = snapshot
        .agents
        .iter()
        .find(|agent| agent.id == "opencode")
        .expect("opencode");
    assert_eq!(opencode.presence, AgentPresence::Candidate);
    assert!(opencode.installations.is_empty());
    assert!(
        opencode
            .evidence
            .iter()
            .any(|item| item.kind == "candidate-path" && item.path.ends_with("opencode.exe")),
    );

    let skills = repository.get_skill_inventory().expect("skills");
    let deep_skill = skills
        .assets
        .iter()
        .find(|asset| asset.name == "deep-review")
        .expect("project skill");
    assert!(deep_skill.occurrences.iter().any(|occurrence| {
        occurrence.scope == agent_show::skills::AssetScope::Project
            && occurrence.project_root.as_deref() == Some(root.to_string_lossy().as_ref())
    }));
    let mcp = repository.get_mcp_inventory().expect("mcp");
    assert!(mcp.assets.iter().any(|asset| asset.name == "deep_fixture"
        && asset.occurrences.iter().any(|occurrence| {
            occurrence.scope == agent_show::skills::AssetScope::Project
                && occurrence.project_root.as_deref() == Some(root.to_string_lossy().as_ref())
        })),);
    let database_bytes = fs::read(&database).expect("database bytes");
    assert!(!contains(
        &database_bytes,
        b"DEEP_SECRET_BODY_MUST_NOT_PERSIST"
    ));
    assert!(!contains(&database_bytes, b"PRIVATE_BODY_CANARY"));
    let progress = progress.lock().expect("progress");
    assert_eq!(
        progress.last().expect("terminal").phase,
        DeepDiscoveryPhase::Completed,
    );
}

#[test]
fn cancellation_during_consolidation_preserves_the_last_complete_snapshot() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path().join("project");
    let database = fixture.path().join("snapshot.db");
    fs::create_dir_all(root.join("portable")).expect("root");
    fs::write(root.join("portable").join("claude.exe"), b"candidate").expect("candidate");
    run_fixture_discovery(&database, "2026-07-29T10:30:00Z", Vec::new()).expect("old snapshot");
    let cancellation = CancellationToken::default();
    let from_progress = cancellation.clone();

    let completion = run_deep_discovery_with_environment(
        &database,
        vec![root],
        &cancellation,
        &isolated_environment(),
        move |progress| {
            if progress.phase == DeepDiscoveryPhase::Consolidating {
                from_progress.cancel();
            }
        },
    )
    .expect("cancelled");

    assert_eq!(completion, DeepDiscoveryCompletion::Cancelled);
    let snapshot = SnapshotRepository::open(&database)
        .expect("repository")
        .get_snapshot()
        .expect("snapshot");
    assert_eq!(snapshot.scanned_at, "2026-07-29T10:30:00Z");
    assert_eq!(snapshot.source, "quick-discovery");
    assert!(
        snapshot
            .agents
            .iter()
            .all(|agent| agent.evidence.is_empty())
    );
}

#[test]
fn persistence_failure_rolls_back_and_preserves_the_previous_snapshot() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path().join("project");
    let database = fixture.path().join("snapshot.db");
    fs::create_dir_all(&root).expect("root");
    fs::write(root.join("codex.exe"), b"candidate").expect("candidate");
    run_fixture_discovery(&database, "2026-07-29T10:30:00Z", Vec::new()).expect("old snapshot");
    Connection::open(&database)
        .expect("database")
        .execute_batch(
            "CREATE TRIGGER reject_deep_agent_insert
             BEFORE INSERT ON agent_runtimes
             BEGIN
               SELECT RAISE(ABORT, 'controlled deep failure');
             END;",
        )
        .expect("trigger");

    assert!(
        run_deep_discovery_with_environment(
            &database,
            vec![root],
            &CancellationToken::default(),
            &isolated_environment(),
            |_| {},
        )
        .is_err(),
    );
    let snapshot = SnapshotRepository::open(&database)
        .expect("repository")
        .get_snapshot()
        .expect("snapshot");
    assert_eq!(snapshot.scanned_at, "2026-07-29T10:30:00Z");
    assert_eq!(snapshot.source, "quick-discovery");
}

fn isolated_environment() -> DeepDiscoveryEnvironment {
    DeepDiscoveryEnvironment::from_parts(
        WindowsEnvironment::from_parts(Vec::new(), Vec::<(String, OsString)>::new()),
        Vec::<(String, OsString)>::new(),
    )
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
