use agent_show::AgentDefinitionCatalog;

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
}
