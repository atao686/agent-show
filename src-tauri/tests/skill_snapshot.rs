use std::fs;

use agent_show::{
    SnapshotRepository, run_fixture_discovery_with_skills,
    skills::{AssetScope, SkillOccurrence, StaticValidity},
};
use rusqlite::Connection;
use sha2::{Digest, Sha256};

#[test]
fn snapshot_merges_only_matching_fingerprints_and_retains_visibility() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let shared = fingerprint("same body");
    run_fixture_discovery_with_skills(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        vec![
            occurrence("codex", "shared", r"C:\one\SKILL.md", &shared),
            occurrence("claude-code", "shared", r"C:\two\SKILL.md", &shared),
        ],
    )
    .expect("persist skill snapshot");

    let repository = SnapshotRepository::open(&database_path).expect("repository");
    let inventory = repository.get_skill_inventory().expect("inventory");
    assert_eq!(inventory.assets.len(), 1);
    assert_eq!(inventory.assets[0].occurrences.len(), 2);
    assert!(!inventory.assets[0].has_name_conflict);
    let snapshot = repository.get_snapshot().expect("snapshot");
    assert_eq!(
        snapshot
            .agents
            .iter()
            .find(|agent| agent.id == "codex")
            .expect("codex")
            .skill_count,
        1
    );
    assert_eq!(
        snapshot
            .agents
            .iter()
            .find(|agent| agent.id == "claude-code")
            .expect("claude")
            .skill_count,
        1
    );
}

#[test]
fn same_name_with_different_content_is_a_conflict_not_a_merge() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    run_fixture_discovery_with_skills(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        vec![
            occurrence(
                "codex",
                "reviewer",
                r"C:\one\SKILL.md",
                &fingerprint("first"),
            ),
            occurrence(
                "codex",
                "reviewer",
                r"C:\two\SKILL.md",
                &fingerprint("second"),
            ),
        ],
    )
    .expect("persist conflicts");

    let inventory = SnapshotRepository::open(&database_path)
        .expect("repository")
        .get_skill_inventory()
        .expect("inventory");
    assert_eq!(inventory.assets.len(), 2);
    assert!(inventory.assets.iter().all(|asset| asset.has_name_conflict));
}

#[test]
fn same_name_without_fingerprints_stays_separate_and_conflicted() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let mut first = occurrence("codex", "unknown", r"C:\one\SKILL.md", "unused");
    first.fingerprint = None;
    first.validity = StaticValidity::Unknown;
    let mut second = occurrence("codex", "unknown", r"C:\two\SKILL.md", "unused");
    second.fingerprint = None;
    second.validity = StaticValidity::Unknown;
    run_fixture_discovery_with_skills(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        vec![first, second],
    )
    .expect("persist unknown identity");

    let inventory = SnapshotRepository::open(&database_path)
        .expect("repository")
        .get_skill_inventory()
        .expect("inventory");
    assert_eq!(inventory.assets.len(), 2);
    assert!(inventory.assets.iter().all(|asset| asset.has_name_conflict));
}

#[test]
fn snapshot_database_never_contains_skill_body() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let body = "TOP_SECRET_SKILL_BODY_MUST_NOT_BE_STORED";
    run_fixture_discovery_with_skills(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        vec![occurrence(
            "codex",
            "private",
            r"C:\private\SKILL.md",
            &fingerprint(body),
        )],
    )
    .expect("persist sanitized snapshot");

    let bytes = fs::read(&database_path).expect("read database bytes");
    assert!(
        !bytes
            .windows(body.len())
            .any(|window| window == body.as_bytes()),
        "complete Skill body must never enter SQLite"
    );
    let connection = Connection::open(&database_path).expect("database");
    let tables: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name IN
             ('skill_assets', 'skill_occurrences', 'skill_visibility', 'skill_name_conflicts')",
            [],
            |row| row.get(0),
        )
        .expect("schema");
    assert_eq!(tables, 4);
}

fn occurrence(
    agent_id: &str,
    name: &str,
    manifest_path: &str,
    fingerprint: &str,
) -> SkillOccurrence {
    SkillOccurrence {
        agent_id: agent_id.to_owned(),
        name: name.to_owned(),
        description: Some("fixture".to_owned()),
        source_path: manifest_path.trim_end_matches(r"\SKILL.md").to_owned(),
        manifest_path: manifest_path.to_owned(),
        scope: AssetScope::User,
        project_root: None,
        fingerprint: Some(fingerprint.to_owned()),
        validity: StaticValidity::Valid,
        validity_detail: "fixture".to_owned(),
        size_bytes: 1,
        modified_unix_ms: 1,
    }
}

fn fingerprint(body: &str) -> String {
    format!("{:x}", Sha256::digest(body.as_bytes()))
}
