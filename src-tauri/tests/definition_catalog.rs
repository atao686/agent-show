use agent_show::{
    AgentDefinitionCatalog, CompatibilitySupport, DefinitionCatalogError, mcp::McpTransport,
};

const MINIMAL_AGENT: &str = r#"{
  "id": "example-agent",
  "name": "Example Agent",
  "commandCandidates": ["example.exe"],
  "configEvidence": ["%USERPROFILE%\\.example"],
  "packageNames": [],
  "skillLocations": [{"scope": "project", "path": ".example\\skills"}],
  "mcpConfigLocations": [],
  "compatibility": {}
}"#;

fn catalog_with_agents(agents: &str) -> String {
    format!(r#"{{"schemaVersion":1,"agents":[{agents}]}}"#)
}

#[test]
fn built_in_agent_definitions_are_declarative_and_complete() {
    let catalog = AgentDefinitionCatalog::built_in().expect("built-in catalog is valid");

    let identities: Vec<_> = catalog
        .agents()
        .iter()
        .map(|agent| (agent.id.as_str(), agent.name.as_str()))
        .collect();

    assert_eq!(
        identities,
        vec![
            ("claude-code", "Claude Code"),
            ("codex", "Codex"),
            ("kimi-cli", "Kimi CLI"),
            ("opencode", "OpenCode"),
        ],
    );

    for agent in catalog.agents() {
        assert_eq!(
            agent.skill_md_support(),
            Some(CompatibilitySupport::Supported),
            "{} should explicitly support skill-md",
            agent.id,
        );
        assert!(
            agent.compatibility_sources().len() >= 2,
            "{} should cite compatibility sources",
            agent.id,
        );
        assert_eq!(
            agent.mcp_transport_support(McpTransport::Stdio),
            Some(CompatibilitySupport::Supported),
        );
        assert_eq!(
            agent.mcp_transport_support(McpTransport::StreamableHttp),
            Some(CompatibilitySupport::Supported),
        );
        assert_eq!(agent.mcp_transport_support(McpTransport::Unknown), None,);
    }

    let claude = &catalog.agents()[0];
    let codex = &catalog.agents()[1];
    let kimi = &catalog.agents()[2];
    let opencode = &catalog.agents()[3];
    assert_eq!(
        claude.mcp_transport_support(McpTransport::Sse),
        Some(CompatibilitySupport::Supported),
    );
    assert_eq!(
        kimi.mcp_transport_support(McpTransport::Sse),
        Some(CompatibilitySupport::Supported),
    );
    assert_eq!(
        codex.mcp_transport_support(McpTransport::Sse),
        Some(CompatibilitySupport::Unsupported),
    );
    assert_eq!(
        opencode.mcp_transport_support(McpTransport::Sse),
        Some(CompatibilitySupport::Unsupported),
    );
}

#[test]
fn catalog_contract_accepts_a_minimal_safe_definition() {
    let catalog =
        AgentDefinitionCatalog::from_json(&catalog_with_agents(MINIMAL_AGENT)).expect("valid");

    assert_eq!(catalog.schema_version(), 1);
    assert_eq!(catalog.agents().len(), 1);
}

#[test]
fn catalog_contract_rejects_version_identity_and_shape_errors() {
    let unsupported =
        catalog_with_agents(MINIMAL_AGENT).replace("\"schemaVersion\":1", "\"schemaVersion\":2");
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&unsupported),
        Err(DefinitionCatalogError::UnsupportedSchemaVersion)
    ));

    assert!(matches!(
        AgentDefinitionCatalog::from_json(r#"{"schemaVersion":1,"agents":[]}"#),
        Err(DefinitionCatalogError::EmptyCatalog)
    ));

    let duplicate = catalog_with_agents(&format!("{MINIMAL_AGENT},{MINIMAL_AGENT}"));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&duplicate),
        Err(DefinitionCatalogError::DuplicateAgentId { index: 1 })
    ));

    let invalid_id = catalog_with_agents(&MINIMAL_AGENT.replace("example-agent", "Example Agent"));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&invalid_id),
        Err(DefinitionCatalogError::InvalidAgentId { index: 0 })
    ));

    let empty_name = catalog_with_agents(&MINIMAL_AGENT.replace("\"Example Agent\"", "\"   \""));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&empty_name),
        Err(DefinitionCatalogError::InvalidAgentName { index: 0 })
    ));

    let missing_command = catalog_with_agents(&MINIMAL_AGENT.replace("[\"example.exe\"]", "[]"));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&missing_command),
        Err(DefinitionCatalogError::MissingCommandCandidate { index: 0 })
    ));

    let unknown_field = catalog_with_agents(&MINIMAL_AGENT.replace(
        "\"compatibility\": {}",
        "\"compatibility\": {}, \"script\": \"run-me\"",
    ));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&unknown_field),
        Err(DefinitionCatalogError::InvalidJson(_))
    ));
}

#[test]
fn catalog_contract_rejects_unsafe_commands_and_paths_without_echoing_values() {
    let unsafe_command =
        catalog_with_agents(&MINIMAL_AGENT.replace("\"example.exe\"", "\"example.exe --version\""));
    let command_error =
        AgentDefinitionCatalog::from_json(&unsafe_command).expect_err("command rejected");
    assert!(matches!(
        command_error,
        DefinitionCatalogError::InvalidCommandCandidate {
            index: 0,
            candidate: 0
        }
    ));
    assert!(!command_error.to_string().contains("--version"));

    let unsafe_evidence = catalog_with_agents(
        &MINIMAL_AGENT.replace("%USERPROFILE%\\\\.example", "%USERPROFILE%\\\\..\\\\secret"),
    );
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&unsafe_evidence),
        Err(DefinitionCatalogError::InvalidConfigEvidencePath { index: 0, path: 0 })
    ));

    for unsafe_path in [
        "C:\\\\Users\\\\example\\\\skills",
        "..\\\\skills",
        ".example\\\\..\\\\skills",
        "%USERPROFILE%\\\\skills\\\\*",
    ] {
        let source = catalog_with_agents(&MINIMAL_AGENT.replace(".example\\\\skills", unsafe_path));
        let error = AgentDefinitionCatalog::from_json(&source).expect_err("path rejected");
        assert!(matches!(
            error,
            DefinitionCatalogError::InvalidAssetPath {
                index: 0,
                field: "skillLocations",
                path: 0
            }
        ));
        assert!(!error.to_string().contains(unsafe_path));
    }
}

#[test]
fn catalog_contract_requires_safe_evidence_backed_compatibility() {
    let missing_source = catalog_with_agents(&MINIMAL_AGENT.replace(
        "\"compatibility\": {}",
        r#""compatibility": {"skillMd": "supported"}"#,
    ));
    assert!(matches!(
        AgentDefinitionCatalog::from_json(&missing_source),
        Err(DefinitionCatalogError::MissingCompatibilitySource { index: 0 })
    ));

    for unsafe_source in [
        "http://example.com/docs",
        "https://user@example.com/docs",
        "https://example.com/docs?token=secret",
        "https://example.com/docs#fragment",
    ] {
        let agent = MINIMAL_AGENT.replace(
            "\"compatibility\": {}",
            &format!(
                r#""compatibility": {{"skillMd": "supported", "sources": ["{unsafe_source}"]}}"#
            ),
        );
        let error =
            AgentDefinitionCatalog::from_json(&catalog_with_agents(&agent)).expect_err("rejected");
        assert!(matches!(
            error,
            DefinitionCatalogError::InvalidCompatibilitySource {
                index: 0,
                source_index: 0
            }
        ));
        assert!(!error.to_string().contains(unsafe_source));
    }
}
