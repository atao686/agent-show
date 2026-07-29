use agent_show::{
    AgentPresence, DiscoveryEvidenceFixture, EvidenceKind, SnapshotRepository,
    run_fixture_discovery,
};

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
            ),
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
    assert_eq!(codex.installations.len(), 1);
    assert_eq!(codex.installations[0].path, r"D:\dev\npm-global\codex.cmd");
    assert!(codex.installations[0].selected_by_path);
    assert_eq!(codex.evidence[0].detail, "当前 PATH 命中");
}
