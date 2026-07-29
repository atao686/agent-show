use std::{ffi::OsString, fs, path::Path};

use agent_show::{
    AgentDefinitionCatalog,
    mcp::{
        McpDiscoveryEnvironment, McpTransport, discover_mcp_occurrences,
        discover_mcp_occurrences_incremental,
    },
    skills::AssetScope,
};

#[test]
fn discovers_declared_user_and_explicit_project_locations_without_cwd() {
    let temp = tempfile::tempdir().expect("temp root");
    let profile = temp.path().join("profile");
    let project = temp.path().join("project");
    let unrelated = temp.path().join("unrelated");
    fs::create_dir_all(project.join(".codex")).expect("project config directory");
    fs::create_dir_all(unrelated.join(".codex")).expect("unrelated config directory");
    write(
        &profile.join(".codex/config.toml"),
        r#"[mcp_servers.user-docs]
command = "user-server"
"#,
    );
    write(
        &project.join(".codex/config.toml"),
        r#"[mcp_servers.project-docs]
url = "https://example.com/project?secret=hidden"
"#,
    );
    write(
        &unrelated.join(".codex/config.toml"),
        r#"[mcp_servers.must-not-appear]
command = "wrong"
"#,
    );

    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let user_only = discover_mcp_occurrences(&catalog, &environment(&profile, Vec::new()));
    assert!(user_only.occurrences.iter().any(|item| {
        item.agent_id == "codex"
            && item.scope == AssetScope::User
            && item.server.name == "user-docs"
    }));
    assert!(
        !user_only
            .occurrences
            .iter()
            .any(|item| item.server.name == "project-docs")
    );

    let with_project =
        discover_mcp_occurrences(&catalog, &environment(&profile, vec![project.clone()]));
    let project_occurrence = with_project
        .occurrences
        .iter()
        .find(|item| item.server.name == "project-docs")
        .expect("explicit project MCP");
    assert_eq!(project_occurrence.scope, AssetScope::Project);
    assert_eq!(
        project_occurrence.project_root.as_deref(),
        Some(project.to_string_lossy().as_ref())
    );
    assert!(
        !with_project
            .occurrences
            .iter()
            .any(|item| item.server.name == "must-not-appear")
    );
}

#[test]
fn matches_claude_embedded_projects_only_for_explicit_roots() {
    let temp = tempfile::tempdir().expect("temp root");
    let profile = temp.path().join("profile");
    let project = temp.path().join("selected");
    let other = temp.path().join("other");
    let body = serde_json::json!({
        "mcpServers": {
            "global": {"command": "global-server"}
        },
        "projects": {
            project.to_string_lossy().to_string(): {
                "mcpServers": {"selected": {"type": "sse", "url": "https://example.com/sse"}}
            },
            other.to_string_lossy().to_string(): {
                "mcpServers": {"other": {"command": "other-server"}}
            }
        }
    });
    write(
        &profile.join(".claude.json"),
        &serde_json::to_string(&body).expect("fixture JSON"),
    );

    let result = discover_mcp_occurrences(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment(&profile, vec![project]),
    );
    assert!(
        result
            .occurrences
            .iter()
            .any(|item| { item.server.name == "global" && item.scope == AssetScope::User })
    );
    let selected = result
        .occurrences
        .iter()
        .find(|item| item.server.name == "selected")
        .expect("selected nested project");
    assert_eq!(selected.scope, AssetScope::Project);
    assert_eq!(selected.server.transport, McpTransport::Sse);
    assert!(
        !result
            .occurrences
            .iter()
            .any(|item| item.server.name == "other")
    );
}

#[test]
fn safe_cache_reuses_unchanged_files_and_isolates_invalid_sources() {
    let temp = tempfile::tempdir().expect("temp root");
    let profile = temp.path().join("profile");
    write(
        &profile.join(".codex/config.toml"),
        r#"[mcp_servers.cached]
command = "server"
env = { TOKEN = "must-not-enter-cache" }
"#,
    );
    write(&profile.join(".claude.json"), r#"{"mcpServers":"invalid""#);
    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let environment = environment(&profile, Vec::new());

    let first = discover_mcp_occurrences_incremental(&catalog, &environment, &[]);
    assert!(
        first
            .occurrences
            .iter()
            .any(|item| item.server.name == "cached")
    );
    assert_eq!(first.findings.len(), 1);
    assert!(!format!("{:?}", first.config_cache).contains("must-not-enter-cache"));

    let second = discover_mcp_occurrences_incremental(&catalog, &environment, &first.config_cache);
    assert_eq!(second.reused_configs, 2);
    assert_eq!(second.occurrences, first.occurrences);
    assert_eq!(second.findings, first.findings);
}

#[cfg(unix)]
#[test]
fn does_not_follow_linked_configuration_files() {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir().expect("temp root");
    let profile = temp.path().join("profile");
    let outside = temp.path().join("outside.toml");
    write(
        &outside,
        r#"[mcp_servers.outside]
command = "must-not-run"
"#,
    );
    fs::create_dir_all(profile.join(".codex")).expect("config directory");
    symlink(&outside, profile.join(".codex/config.toml")).expect("config link");

    let result = discover_mcp_occurrences(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &environment(&profile, Vec::new()),
    );
    assert!(result.occurrences.is_empty());
}

fn environment(profile: &Path, project_roots: Vec<std::path::PathBuf>) -> McpDiscoveryEnvironment {
    McpDiscoveryEnvironment::from_parts(
        [
            (
                "USERPROFILE".to_owned(),
                OsString::from(profile.as_os_str()),
            ),
            (
                "APPDATA".to_owned(),
                OsString::from(profile.join("AppData")),
            ),
        ],
        project_roots,
    )
}

fn write(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, body).expect("write fixture");
}
