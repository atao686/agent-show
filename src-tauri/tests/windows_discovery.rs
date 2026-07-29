use std::{collections::HashMap, ffi::OsString, fs, path::PathBuf};

use agent_show::{
    AgentDefinitionCatalog, EvidenceKind,
    windows::{
        WindowsEnvironment, discover_windows_evidence, discover_windows_evidence_incremental,
    },
};

#[test]
fn windows_discovery_preserves_path_instances_without_executing_them() {
    let temp = tempfile::tempdir().expect("create test root");
    let first_bin = temp.path().join("FIRST-BIN");
    let second_bin = temp.path().join("second-bin");
    fs::create_dir_all(&first_bin).expect("create first PATH directory");
    fs::create_dir_all(&second_bin).expect("create second PATH directory");

    let execution_marker = temp.path().join("agent-was-executed");
    fs::write(
        first_bin.join("codex.cmd"),
        format!(
            "@echo off\r\necho executed>{}\r\n",
            execution_marker.display()
        ),
    )
    .expect("write inert command sentinel");
    fs::write(second_bin.join("codex.exe"), b"not a real executable")
        .expect("write inert executable sentinel");

    let package_dir = first_bin.join("node_modules").join("@openai").join("codex");
    fs::create_dir_all(&package_dir).expect("create trusted package directory");
    fs::write(
        package_dir.join("package.json"),
        r#"{"name":"@openai/codex","version":"1.2.3","secret":"must-not-escape"}"#,
    )
    .expect("write package metadata");

    let profile = temp.path().join("Profile");
    fs::create_dir_all(profile.join(".claude")).expect("create config evidence");
    let environment = environment(
        vec![first_bin.clone(), first_bin, second_bin],
        &profile,
        &temp.path().join("AppData"),
    );

    let evidence = discover_windows_evidence(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment,
    );
    let codex: Vec<_> = evidence
        .iter()
        .filter(|item| item.agent_id == "codex" && item.kind == EvidenceKind::PathCommand)
        .collect();

    assert_eq!(codex.len(), 2);
    assert!(codex[0].selected_by_path);
    assert_eq!(codex[0].version.as_deref(), Some("1.2.3"));
    assert!(!codex[1].selected_by_path);
    assert!(
        !execution_marker.exists(),
        "discovery must not execute commands"
    );
    assert!(
        evidence
            .iter()
            .all(|item| !item.detail.contains("must-not-escape"))
    );

    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let first = discover_windows_evidence_incremental(&catalog, &environment, &[]);
    let second =
        discover_windows_evidence_incremental(&catalog, &environment, &first.package_records);
    assert_eq!(first.reused_package_records, 0);
    assert_eq!(second.reused_package_records, 1);
    assert_eq!(first.evidence, second.evidence);
}

#[test]
fn windows_discovery_retains_config_evidence_and_isolates_missing_sources() {
    let temp = tempfile::tempdir().expect("create test root");
    let profile = temp.path().join("Profile");
    fs::create_dir_all(profile.join(".claude")).expect("create Claude config");
    fs::create_dir_all(profile.join(".codex")).expect("create Codex config");
    let environment = environment(
        vec![temp.path().join("missing-bin")],
        &profile,
        &temp.path().join("missing-app-data"),
    );

    let evidence = discover_windows_evidence(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment,
    );

    assert!(evidence.iter().any(|item| {
        item.agent_id == "claude-code" && item.kind == EvidenceKind::ConfigDirectory
    }));
    assert!(
        evidence
            .iter()
            .any(|item| { item.agent_id == "codex" && item.kind == EvidenceKind::ConfigDirectory })
    );
    assert!(!evidence.iter().any(|item| item.agent_id == "opencode"));
}

fn environment(
    path_entries: Vec<PathBuf>,
    profile: &std::path::Path,
    app_data: &std::path::Path,
) -> WindowsEnvironment {
    WindowsEnvironment::from_parts(
        path_entries,
        HashMap::from([
            (
                "USERPROFILE".to_owned(),
                OsString::from(profile.as_os_str()),
            ),
            ("APPDATA".to_owned(), OsString::from(app_data.as_os_str())),
        ]),
    )
}
