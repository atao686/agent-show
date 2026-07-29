use std::fs;

use agent_show::{
    SnapshotRepository,
    mcp::{
        McpConfigAnalysis, McpConfigCacheEntry, McpDiscoveryResult, McpOccurrence,
        McpSourceFinding, parse_mcp_config,
    },
    run_fixture_discovery_with_assets,
    skills::{AssetScope, StaticValidity},
};
use rusqlite::Connection;

const CANARY: &str = "AGENT_SHOW_MCP_SECRET_CANARY_7e2b";

#[test]
fn snapshot_merges_matching_safe_fingerprints_and_retains_visibility() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let server = one_server(
        "codex",
        r#"[mcp_servers.docs]
command = "docs-server"
args = ["--mode", "read-only"]
"#,
    );
    let result = McpDiscoveryResult {
        occurrences: vec![
            occurrence("codex", r"C:\one\config.toml", server.clone()),
            occurrence("claude-code", r"C:\two\.mcp.json", server),
        ],
        ..McpDiscoveryResult::default()
    };
    run_fixture_discovery_with_assets(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        Vec::new(),
        result,
    )
    .expect("persist MCP snapshot");

    let repository = SnapshotRepository::open(&database_path).expect("repository");
    let inventory = repository.get_mcp_inventory().expect("inventory");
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
            .mcp_count,
        1
    );
    assert_eq!(
        snapshot
            .agents
            .iter()
            .find(|agent| agent.id == "claude-code")
            .expect("claude")
            .mcp_count,
        1
    );
}

#[test]
fn same_name_with_different_safe_identity_is_conflicted_not_merged() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let first = one_server(
        "codex",
        r#"[mcp_servers.docs]
url = "https://one.example.com/mcp"
"#,
    );
    let second = one_server(
        "codex",
        r#"[mcp_servers.docs]
url = "https://two.example.com/mcp"
"#,
    );
    run_fixture_discovery_with_assets(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        Vec::new(),
        McpDiscoveryResult {
            occurrences: vec![
                occurrence("codex", r"C:\one\config.toml", first),
                occurrence("codex", r"C:\two\config.toml", second),
            ],
            ..McpDiscoveryResult::default()
        },
    )
    .expect("persist conflicts");

    let inventory = SnapshotRepository::open(&database_path)
        .expect("repository")
        .get_mcp_inventory()
        .expect("inventory");
    assert_eq!(inventory.assets.len(), 2);
    assert!(inventory.assets.iter().all(|asset| asset.has_name_conflict));
}

#[test]
fn dto_database_and_cache_never_contain_secret_values_or_raw_arguments() {
    let temp = tempfile::tempdir().expect("temp database root");
    let database_path = temp.path().join("snapshot.db");
    let body = format!(
        r#"[mcp_servers.private]
command = "private-server"
args = ["--token", "{CANARY}", "--safe", "visible-only-in-fingerprint"]
env = {{ API_TOKEN = "{CANARY}" }}
http_headers = {{ Authorization = "{CANARY}" }}
"#
    );
    let analysis = parse_mcp_config("codex", body.as_bytes());
    let server = analysis.servers[0].clone();
    let result = McpDiscoveryResult {
        occurrences: vec![occurrence(
            "codex",
            r"C:\private\config.toml",
            server.clone(),
        )],
        findings: vec![McpSourceFinding {
            agent_id: "codex".to_owned(),
            config_path: r"C:\broken\config.toml".to_owned(),
            scope: AssetScope::User,
            project_root: None,
            validity: StaticValidity::Invalid,
            detail: "Codex MCP TOML 无法解析".to_owned(),
        }],
        config_cache: vec![McpConfigCacheEntry {
            agent_id: "codex".to_owned(),
            config_path: r"C:\private\config.toml".to_owned(),
            scope: AssetScope::User,
            project_root: None,
            size_bytes: body.len() as u64,
            modified_unix_ms: 1,
            servers: vec![server],
            finding: None,
        }],
        reused_configs: 0,
    };
    run_fixture_discovery_with_assets(
        &database_path,
        "2026-07-29T12:00:00Z",
        Vec::new(),
        Vec::new(),
        result,
    )
    .expect("persist sanitized MCP snapshot");

    let repository = SnapshotRepository::open(&database_path).expect("repository");
    let dto = repository.get_mcp_inventory().expect("MCP inventory");
    let dto_json = serde_json::to_string(&dto).expect("serialize DTO");
    assert!(!dto_json.contains(CANARY));
    assert!(!dto_json.contains("visible-only-in-fingerprint"));
    assert!(dto_json.contains("API_TOKEN"));
    assert!(dto_json.contains("Authorization"));

    let bytes = fs::read(&database_path).expect("read database bytes");
    assert!(!contains(&bytes, CANARY.as_bytes()));
    assert!(!contains(&bytes, b"visible-only-in-fingerprint"));

    let connection = Connection::open(&database_path).expect("database");
    let tables: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name IN
             ('mcp_assets', 'mcp_occurrences', 'mcp_visibility',
              'mcp_name_conflicts', 'mcp_source_findings', 'mcp_config_cache')",
            [],
            |row| row.get(0),
        )
        .expect("schema");
    assert_eq!(tables, 6);
    let snapshot = repository.get_snapshot().expect("snapshot");
    assert_eq!(
        snapshot
            .agents
            .iter()
            .find(|agent| agent.id == "codex")
            .expect("codex")
            .warning_count,
        1
    );
}

fn one_server(agent_id: &str, body: &str) -> agent_show::mcp::SanitizedMcpServer {
    let McpConfigAnalysis { mut servers, .. } = parse_mcp_config(agent_id, body.as_bytes());
    assert_eq!(servers.len(), 1);
    servers.remove(0)
}

fn occurrence(
    agent_id: &str,
    config_path: &str,
    server: agent_show::mcp::SanitizedMcpServer,
) -> McpOccurrence {
    McpOccurrence {
        agent_id: agent_id.to_owned(),
        config_path: config_path.to_owned(),
        scope: AssetScope::User,
        project_root: None,
        server,
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
