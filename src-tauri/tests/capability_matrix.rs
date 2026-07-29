use agent_show::{
    AgentDefinitionCatalog, CapabilityAssetKind, CapabilityRelation, McpAssetDto, McpInventoryDto,
    McpOccurrenceDto, SkillAssetDto, SkillInventoryDto, SkillOccurrenceDto,
    build_capability_matrix,
    mcp::McpTransport,
    skills::{AssetScope, StaticValidity},
};

fn skill_occurrence(id: i64, agent_ids: &[&str]) -> SkillOccurrenceDto {
    SkillOccurrenceDto {
        id,
        source_path: format!("C:\\skills\\{id}"),
        scope: AssetScope::User,
        project_root: None,
        fingerprint: Some(format!("skill-{id}")),
        validity: StaticValidity::Valid,
        validity_detail: "valid".to_owned(),
        agent_ids: agent_ids.iter().map(|value| (*value).to_owned()).collect(),
    }
}

fn mcp_asset(id: &str, transport: McpTransport, occurrences: Vec<McpOccurrenceDto>) -> McpAssetDto {
    McpAssetDto {
        id: id.to_owned(),
        name: id.to_owned(),
        transport,
        command: None,
        endpoint: None,
        environment_names: Vec::new(),
        header_names: Vec::new(),
        argument_count: 0,
        redacted_argument_count: 0,
        fingerprint: Some(format!("{id}-fingerprint")),
        has_name_conflict: false,
        occurrences,
    }
}

#[test]
fn visibility_wins_over_theoretical_compatibility_and_rows_remain_distinct() {
    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let skills = SkillInventoryDto {
        assets: vec![
            SkillAssetDto {
                id: "skill:a".to_owned(),
                name: "same-name".to_owned(),
                description: None,
                fingerprint: Some("a".to_owned()),
                has_name_conflict: true,
                occurrences: vec![skill_occurrence(1, &["codex"])],
            },
            SkillAssetDto {
                id: "skill:b".to_owned(),
                name: "same-name".to_owned(),
                description: None,
                fingerprint: Some("b".to_owned()),
                has_name_conflict: true,
                occurrences: vec![skill_occurrence(2, &[])],
            },
        ],
    };
    let mcp = McpInventoryDto {
        assets: vec![mcp_asset(
            "legacy-sse",
            McpTransport::Sse,
            vec![McpOccurrenceDto {
                id: 7,
                config_path: "C:\\config.toml".to_owned(),
                scope: AssetScope::User,
                project_root: None,
                validity: StaticValidity::Valid,
                validity_detail: "valid".to_owned(),
                agent_ids: vec!["codex".to_owned()],
            }],
        )],
        findings: Vec::new(),
    };

    let matrix = build_capability_matrix(&catalog, &skills, &mcp);
    assert_eq!(matrix.rows.len(), 3);
    assert_eq!(
        matrix
            .rows
            .iter()
            .filter(|row| row.asset_name == "same-name")
            .count(),
        2,
    );
    let skill = matrix
        .rows
        .iter()
        .find(|row| row.asset_id == "skill:a")
        .expect("skill row");
    assert_eq!(skill.asset_kind, CapabilityAssetKind::Skill);
    let codex = skill
        .cells
        .iter()
        .find(|cell| cell.agent_id == "codex")
        .expect("codex cell");
    assert_eq!(codex.relation, CapabilityRelation::Visible);
    assert_eq!(codex.occurrences.len(), 1);
    assert!(codex.definition_sources.is_empty());

    let sse = matrix
        .rows
        .iter()
        .find(|row| row.asset_id == "legacy-sse")
        .expect("mcp row");
    let codex = sse
        .cells
        .iter()
        .find(|cell| cell.agent_id == "codex")
        .expect("codex cell");
    assert_eq!(codex.relation, CapabilityRelation::Visible);
}

#[test]
fn missing_visibility_uses_explicit_support_and_unknown_transport_stays_unknown() {
    let catalog = AgentDefinitionCatalog::built_in().expect("catalog");
    let skills = SkillInventoryDto { assets: Vec::new() };
    let mcp = McpInventoryDto {
        assets: vec![
            mcp_asset("legacy-sse", McpTransport::Sse, Vec::new()),
            mcp_asset("mystery", McpTransport::Unknown, Vec::new()),
        ],
        findings: Vec::new(),
    };

    let matrix = build_capability_matrix(&catalog, &skills, &mcp);
    let sse = matrix
        .rows
        .iter()
        .find(|row| row.asset_id == "legacy-sse")
        .expect("sse row");
    assert_eq!(
        sse.cells
            .iter()
            .find(|cell| cell.agent_id == "claude-code")
            .expect("claude")
            .relation,
        CapabilityRelation::Compatible,
    );
    assert_eq!(
        sse.cells
            .iter()
            .find(|cell| cell.agent_id == "codex")
            .expect("codex")
            .relation,
        CapabilityRelation::Incompatible,
    );
    let unknown = matrix
        .rows
        .iter()
        .find(|row| row.asset_id == "mystery")
        .expect("unknown row");
    assert!(
        unknown
            .cells
            .iter()
            .all(|cell| cell.relation == CapabilityRelation::Unknown),
    );
}

#[test]
fn empty_inventories_produce_an_empty_matrix_with_catalog_agents() {
    let matrix = build_capability_matrix(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        &SkillInventoryDto { assets: Vec::new() },
        &McpInventoryDto {
            assets: Vec::new(),
            findings: Vec::new(),
        },
    );
    assert_eq!(matrix.agents.len(), 4);
    assert!(matrix.rows.is_empty());
}
