use std::fs;

use agent_show::{
    AgentShowError, SnapshotRepository, run_fixture_discovery_with_skills,
    skills::{SkillDiscoveryEnvironment, SkillPreviewError, discover_skill_occurrences},
};
use rusqlite::Connection;
use sha2::Digest;

#[test]
fn preview_reads_only_the_selected_unchanged_occurrence() {
    let fixture = Fixture::new();
    let repository = fixture.repository();
    let inventory = repository.get_skill_inventory().expect("inventory");
    let occurrence_id = inventory.assets[0].occurrences[0].id;

    let preview = repository.preview_skill(occurrence_id).expect("preview");
    assert_eq!(preview.occurrence_id, occurrence_id);
    assert!(preview.content.contains("SAFE_PREVIEW_BODY"));

    fs::write(
        fixture.manifest_path(),
        "---\nname: safe\ndescription: changed\n---\nCHANGED_BODY",
    )
    .expect("modify manifest");
    assert!(matches!(
        repository.preview_skill(occurrence_id),
        Err(AgentShowError::SkillPreview(SkillPreviewError::Stale))
    ));
}

#[test]
fn preview_rejects_unknown_ids_and_paths_outside_the_occurrence() {
    let fixture = Fixture::new();
    let repository = fixture.repository();
    assert!(matches!(
        repository.preview_skill(i64::MAX),
        Err(AgentShowError::SkillOccurrenceNotFound)
    ));

    let occurrence_id =
        repository.get_skill_inventory().expect("inventory").assets[0].occurrences[0].id;
    let outside = fixture.root.path().join("outside").join("SKILL.md");
    fs::create_dir_all(outside.parent().expect("outside parent")).expect("outside directory");
    fs::copy(fixture.manifest_path(), &outside).expect("same fingerprint outside file");
    Connection::open(&fixture.database_path)
        .expect("database")
        .execute(
            "UPDATE skill_occurrences SET manifest_path = ?1 WHERE id = ?2",
            rusqlite::params![outside.to_string_lossy(), occurrence_id],
        )
        .expect("controlled path tamper");

    assert!(matches!(
        repository.preview_skill(occurrence_id),
        Err(AgentShowError::SkillPreview(
            SkillPreviewError::OutsideOccurrence
        ))
    ));
}

#[test]
fn preview_rejects_oversized_and_non_utf8_manifests() {
    let fixture = Fixture::new();
    let repository = fixture.repository();
    let occurrence_id =
        repository.get_skill_inventory().expect("inventory").assets[0].occurrences[0].id;

    fs::write(fixture.manifest_path(), vec![b'a'; 1024 * 1024 + 1]).expect("oversized manifest");
    assert!(matches!(
        repository.preview_skill(occurrence_id),
        Err(AgentShowError::SkillPreview(SkillPreviewError::TooLarge))
    ));

    let invalid = [0xff, 0xfe];
    fs::write(fixture.manifest_path(), invalid).expect("invalid utf8 manifest");
    let invalid_fingerprint = format!("{:x}", sha2::Sha256::digest(invalid));
    Connection::open(&fixture.database_path)
        .expect("database")
        .execute(
            "UPDATE skill_occurrences SET fingerprint = ?1 WHERE id = ?2",
            rusqlite::params![invalid_fingerprint, occurrence_id],
        )
        .expect("controlled fingerprint update");
    assert!(matches!(
        repository.preview_skill(occurrence_id),
        Err(AgentShowError::SkillPreview(
            SkillPreviewError::InvalidEncoding
        ))
    ));
}

struct Fixture {
    root: tempfile::TempDir,
    database_path: std::path::PathBuf,
    profile: std::path::PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("temp root");
        let profile = root.path().join("Profile");
        let skill = profile.join(".codex/skills/safe");
        fs::create_dir_all(&skill).expect("skill directory");
        fs::write(
            skill.join("SKILL.md"),
            "---\nname: safe\ndescription: Safe preview\n---\nSAFE_PREVIEW_BODY",
        )
        .expect("skill manifest");
        let environment = SkillDiscoveryEnvironment::from_parts(
            [(
                "USERPROFILE".to_owned(),
                std::ffi::OsString::from(profile.as_os_str()),
            )],
            Vec::new(),
        );
        let skills = discover_skill_occurrences(
            &agent_show::AgentDefinitionCatalog::built_in().expect("catalog"),
            &environment,
        );
        let database_path = root.path().join("snapshot.db");
        run_fixture_discovery_with_skills(
            &database_path,
            "2026-07-29T12:00:00Z",
            Vec::new(),
            skills,
        )
        .expect("snapshot");
        Self {
            root,
            database_path,
            profile,
        }
    }

    fn repository(&self) -> SnapshotRepository {
        SnapshotRepository::open(&self.database_path).expect("repository")
    }

    fn manifest_path(&self) -> std::path::PathBuf {
        self.profile.join(".codex/skills/safe/SKILL.md")
    }
}
