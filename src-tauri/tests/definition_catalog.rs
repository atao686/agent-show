use agent_show::{AgentDefinitionCatalog, CompatibilitySupport, mcp::McpTransport};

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
