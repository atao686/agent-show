use agent_show::{
    AgentPresence, DiscoveryEvidenceFixture, EvidenceKind, SnapshotRepository,
    run_fixture_discovery,
};
use rusqlite::Connection;

#[test]
fn controlled_windows_evidence_becomes_a_queryable_sanitized_snapshot() {
    let temp_dir = tempfile::tempdir().expect("create isolated scan directory");
    let database_path = temp_dir.path().join("snapshot.db");

    run_fixture_discovery(
        &database_path,
        "2026-07-29T10:30:00+08:00",
        vec![
            DiscoveryEvidenceFixture::new(
                "claude-code",
                EvidenceKind::ConfigDirectory,
                r"C:\Users\Administrator\.claude",
                "发现用户配置目录",
            ),
            DiscoveryEvidenceFixture::new(
                "codex",
                EvidenceKind::PathCommand,
                r"D:\dev\npm-global\codex.cmd",
                "当前 PATH 命中",
            )
            .with_version("0.42.0"),
            DiscoveryEvidenceFixture::new(
                "codex",
                EvidenceKind::PathCommand,
                r"C:\portable\codex.exe",
                "PATH 中的其他命令实例",
            )
            .with_selected_by_path(false),
            DiscoveryEvidenceFixture::new(
                "kimi-cli",
                EvidenceKind::PathCommand,
                r"D:\agent\kimi-code\bin\kimi.exe",
                "当前 PATH 命中",
            ),
        ],
    )
    .expect("fixture discovery succeeds");

    let snapshot = SnapshotRepository::open(&database_path)
        .expect("snapshot repository opens")
        .get_snapshot()
        .expect("frontend snapshot is queryable");

    assert_eq!(snapshot.scanned_at, "2026-07-29T10:30:00+08:00");
    assert_eq!(snapshot.source, "quick-discovery");
    assert_eq!(snapshot.duration_ms, 0);
    assert_eq!(snapshot.agents.len(), 4);

    let states: Vec<_> = snapshot
        .agents
        .iter()
        .map(|agent| (agent.name.as_str(), agent.presence))
        .collect();
    assert_eq!(
        states,
        vec![
            ("Claude Code", AgentPresence::ConfigOnly),
            ("Codex", AgentPresence::CommandAvailable),
            ("Kimi CLI", AgentPresence::CommandAvailable),
            ("OpenCode", AgentPresence::NotFound),
        ],
    );

    let codex = snapshot
        .agents
        .iter()
        .find(|agent| agent.id == "codex")
        .expect("Codex is always represented");
    assert_eq!(codex.installations.len(), 2);
    assert_eq!(codex.installations[0].path, r"D:\dev\npm-global\codex.cmd");
    assert!(codex.installations[0].selected_by_path);
    assert_eq!(codex.installations[0].version.as_deref(), Some("0.42.0"));
    assert!(!codex.installations[1].selected_by_path);
    assert_eq!(codex.evidence[0].detail, "当前 PATH 命中");
}

#[test]
fn all_presence_states_are_derived_from_retained_evidence() {
    let cases = [
        (
            Some(EvidenceKind::PathCommand),
            AgentPresence::CommandAvailable,
        ),
        (
            Some(EvidenceKind::InstallationRecord),
            AgentPresence::InstallationFound,
        ),
        (
            Some(EvidenceKind::ConfigDirectory),
            AgentPresence::ConfigOnly,
        ),
        (Some(EvidenceKind::CandidatePath), AgentPresence::Candidate),
        (None, AgentPresence::NotFound),
    ];

    for (index, (kind, expected)) in cases.into_iter().enumerate() {
        let temp_dir = tempfile::tempdir().expect("create isolated scan directory");
        let database_path = temp_dir.path().join("snapshot.db");
        let evidence = kind
            .map(|kind| {
                vec![DiscoveryEvidenceFixture::new(
                    "claude-code",
                    kind,
                    format!(r"C:\fixture\{index}"),
                    "受控证据",
                )]
            })
            .unwrap_or_default();

        run_fixture_discovery(&database_path, "2026-07-29T10:30:00+08:00", evidence)
            .expect("fixture discovery succeeds");
        let snapshot = SnapshotRepository::open(&database_path)
            .expect("snapshot repository")
            .get_snapshot()
            .expect("snapshot");
        let claude = snapshot
            .agents
            .iter()
            .find(|agent| agent.id == "claude-code")
            .expect("Claude is represented");
        assert_eq!(claude.presence, expected);
    }
}

#[test]
fn failed_snapshot_replacement_preserves_the_last_complete_snapshot() {
    let temp_dir = tempfile::tempdir().expect("create isolated scan directory");
    let database_path = temp_dir.path().join("snapshot.db");
    run_fixture_discovery(&database_path, "2026-07-29T10:30:00Z", Vec::new())
        .expect("initial snapshot");

    Connection::open(&database_path)
        .expect("open database")
        .execute_batch(
            "CREATE TRIGGER reject_agent_insert
             BEFORE INSERT ON agent_runtimes
             BEGIN
               SELECT RAISE(ABORT, 'controlled failure');
             END;",
        )
        .expect("install controlled failure");

    assert!(run_fixture_discovery(&database_path, "2026-07-29T11:00:00Z", Vec::new()).is_err());
    let snapshot = SnapshotRepository::open(&database_path)
        .expect("snapshot repository")
        .get_snapshot()
        .expect("last snapshot remains readable");
    assert_eq!(snapshot.scanned_at, "2026-07-29T10:30:00Z");
    assert_eq!(snapshot.agents.len(), 4);
}

#[test]
fn legacy_snapshot_schema_gains_duration_and_version_columns() {
    let temp_dir = tempfile::tempdir().expect("create isolated scan directory");
    let database_path = temp_dir.path().join("snapshot.db");
    Connection::open(&database_path)
        .expect("create legacy database")
        .execute_batch(
            "CREATE TABLE scan_metadata (
               id INTEGER PRIMARY KEY,
               scanned_at TEXT NOT NULL,
               source TEXT NOT NULL
             );
             CREATE TABLE runtime_installations (
               id INTEGER PRIMARY KEY,
               agent_id TEXT NOT NULL,
               path TEXT NOT NULL,
               selected_by_path INTEGER NOT NULL,
               ordinal INTEGER NOT NULL
             );",
        )
        .expect("create legacy schema");

    run_fixture_discovery(
        &database_path,
        "2026-07-29T12:00:00Z",
        vec![
            DiscoveryEvidenceFixture::new(
                "codex",
                EvidenceKind::PathCommand,
                r"D:\dev\npm-global\codex.cmd",
                "当前 PATH 命中",
            )
            .with_version("1.0.0"),
        ],
    )
    .expect("legacy schema migrates");
    let snapshot = SnapshotRepository::open(&database_path)
        .expect("snapshot repository")
        .get_snapshot()
        .expect("migrated snapshot");

    assert_eq!(snapshot.duration_ms, 0);
    assert_eq!(
        snapshot.agents[1].installations[0].version.as_deref(),
        Some("1.0.0")
    );
}
