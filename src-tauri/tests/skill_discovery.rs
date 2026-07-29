use std::{collections::HashMap, ffi::OsString, fs};

use agent_show::{
    AgentDefinitionCatalog,
    skills::{
        AssetScope, SkillDiscoveryEnvironment, StaticValidity, discover_skill_occurrences,
        discover_skill_occurrences_incremental,
    },
};

#[test]
fn skill_discovery_keeps_agent_visibility_and_requires_explicit_project_roots() {
    let temp = tempfile::tempdir().expect("create test root");
    let profile = temp.path().join("Profile");
    write_skill(
        &profile.join(".codex/skills/shared"),
        "shared",
        "A shared skill",
    );
    write_skill(
        &profile.join(".agents/skills/shared-copy"),
        "shared",
        "A shared skill",
    );
    let project = temp.path().join("Project");
    write_skill(
        &project.join(".agents/skills/project-skill"),
        "project-skill",
        "Project only",
    );

    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let user_only = discover_skill_occurrences(
        &catalog,
        &environment(&profile, &temp.path().join("AppData"), Vec::new()),
    );
    assert_eq!(
        user_only
            .iter()
            .filter(|item| item.agent_id == "codex")
            .count(),
        2
    );
    assert!(user_only.iter().all(|item| item.scope == AssetScope::User));
    assert!(user_only.iter().all(|item| {
        item.fingerprint
            .as_deref()
            .is_some_and(|value| value.len() == 64)
    }));

    let with_project = discover_skill_occurrences(
        &catalog,
        &environment(
            &profile,
            &temp.path().join("AppData"),
            vec![project.clone()],
        ),
    );
    let project_occurrence = with_project
        .iter()
        .find(|item| item.name == "project-skill")
        .expect("explicit project skill");
    assert_eq!(project_occurrence.scope, AssetScope::Project);
    assert_eq!(
        project_occurrence.project_root.as_deref(),
        Some(project.to_string_lossy().as_ref())
    );
}

#[test]
fn skill_discovery_reports_static_validity_without_blocking_other_skills() {
    let temp = tempfile::tempdir().expect("create test root");
    let profile = temp.path().join("Profile");
    write_skill(
        &profile.join(".codex/skills/valid"),
        "valid",
        "Valid description",
    );
    let warning = profile.join(".codex/skills/warning");
    fs::create_dir_all(&warning).expect("warning directory");
    fs::write(warning.join("SKILL.md"), "# no frontmatter").expect("warning manifest");
    let invalid = profile.join(".codex/skills/invalid");
    fs::create_dir_all(&invalid).expect("invalid directory");
    fs::write(invalid.join("SKILL.md"), [0xff, 0xfe]).expect("invalid utf8 manifest");
    let too_large = profile.join(".codex/skills/too-large");
    fs::create_dir_all(&too_large).expect("large directory");
    fs::write(too_large.join("SKILL.md"), vec![b'a'; 1024 * 1024 + 1]).expect("large manifest");

    let occurrences = discover_skill_occurrences(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment(&profile, &temp.path().join("AppData"), Vec::new()),
    );
    let states: HashMap<_, _> = occurrences
        .iter()
        .filter(|item| item.agent_id == "codex")
        .map(|item| (item.name.as_str(), item.validity))
        .collect();

    assert_eq!(states.get("valid"), Some(&StaticValidity::Valid));
    assert_eq!(states.get("warning"), Some(&StaticValidity::Warning));
    assert_eq!(states.get("invalid"), Some(&StaticValidity::Invalid));
    assert_eq!(states.get("too-large"), Some(&StaticValidity::Invalid));
}

#[test]
fn skill_discovery_does_not_follow_linked_skill_directories() {
    let temp = tempfile::tempdir().expect("create test root");
    let profile = temp.path().join("Profile");
    let skills = profile.join(".codex/skills");
    fs::create_dir_all(&skills).expect("skills root");
    let outside = temp.path().join("outside");
    write_skill(&outside, "outside", "Must not be discovered");

    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(&outside, skills.join("linked"))
        .expect("create directory link");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, skills.join("linked")).expect("create directory link");

    let occurrences = discover_skill_occurrences(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment(&profile, &temp.path().join("AppData"), Vec::new()),
    );
    assert!(!occurrences.iter().any(|item| item.name == "outside"));
}

#[test]
fn unchanged_manifests_reuse_cached_fingerprints_and_changes_invalidate_them() {
    let temp = tempfile::tempdir().expect("create test root");
    let profile = temp.path().join("Profile");
    let skill = profile.join(".codex/skills/cached");
    write_skill(&skill, "cached", "First");
    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let environment = environment(&profile, &temp.path().join("AppData"), Vec::new());

    let first = discover_skill_occurrences_incremental(&catalog, &environment, &[]);
    assert_eq!(first.reused_manifests, 0);
    let second =
        discover_skill_occurrences_incremental(&catalog, &environment, &first.manifest_cache);
    assert_eq!(second.reused_manifests, 1);
    assert_eq!(first.occurrences, second.occurrences);

    write_skill(&skill, "cached", "A longer changed description");
    let third =
        discover_skill_occurrences_incremental(&catalog, &environment, &second.manifest_cache);
    assert_eq!(third.reused_manifests, 0);
    assert_ne!(
        second.occurrences[0].fingerprint,
        third.occurrences[0].fingerprint
    );
}

fn write_skill(directory: &std::path::Path, name: &str, description: &str) {
    fs::create_dir_all(directory).expect("create skill directory");
    fs::write(
        directory.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: {description}\n---\n\n# {name}\n"),
    )
    .expect("write skill");
}

fn environment(
    profile: &std::path::Path,
    app_data: &std::path::Path,
    project_roots: Vec<std::path::PathBuf>,
) -> SkillDiscoveryEnvironment {
    SkillDiscoveryEnvironment::from_parts(
        HashMap::from([
            (
                "USERPROFILE".to_owned(),
                OsString::from(profile.as_os_str()),
            ),
            ("APPDATA".to_owned(), OsString::from(app_data.as_os_str())),
        ]),
        project_roots,
    )
}
