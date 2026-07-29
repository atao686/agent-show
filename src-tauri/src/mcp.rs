//! Read-only MCP configuration discovery and sanitization.
//!
//! Raw configuration values are confined to parser-local values. Every public
//! type in this module is safe to serialize, persist, cache, or debug.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

use crate::{
    AgentDefinitionCatalog, AssetScopeDefinition,
    skills::{AssetScope, StaticValidity},
};

pub const MAX_MCP_CONFIG_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum McpTransport {
    Stdio,
    StreamableHttp,
    Sse,
    Unknown,
}

impl McpTransport {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Stdio => "stdio",
            Self::StreamableHttp => "streamable-http",
            Self::Sse => "sse",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizedMcpServer {
    pub name: String,
    pub transport: McpTransport,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    pub environment_names: Vec<String>,
    pub header_names: Vec<String>,
    pub argument_count: u32,
    pub redacted_argument_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    pub validity: StaticValidity,
    pub validity_detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigFinding {
    pub validity: StaticValidity,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfigAnalysis {
    pub servers: Vec<SanitizedMcpServer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finding: Option<McpConfigFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpOccurrence {
    pub agent_id: String,
    pub config_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub server: SanitizedMcpServer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpSourceFinding {
    pub agent_id: String,
    pub config_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub validity: StaticValidity,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpConfigCacheEntry {
    pub agent_id: String,
    pub config_path: String,
    pub scope: AssetScope,
    pub project_root: Option<String>,
    pub size_bytes: u64,
    pub modified_unix_ms: u64,
    pub servers: Vec<SanitizedMcpServer>,
    pub finding: Option<McpConfigFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpDiscoveryResult {
    pub occurrences: Vec<McpOccurrence>,
    pub findings: Vec<McpSourceFinding>,
    pub config_cache: Vec<McpConfigCacheEntry>,
    pub reused_configs: usize,
}

#[derive(Debug, Clone)]
pub struct McpDiscoveryEnvironment {
    variables: HashMap<String, OsString>,
    project_roots: Vec<PathBuf>,
}

impl McpDiscoveryEnvironment {
    pub fn current_user_only() -> Self {
        Self::current_with_projects(Vec::new())
    }

    pub fn current_with_projects(project_roots: Vec<PathBuf>) -> Self {
        Self {
            variables: env::vars_os()
                .filter_map(|(name, value)| {
                    name.to_str().map(|name| (name.to_ascii_uppercase(), value))
                })
                .collect(),
            project_roots,
        }
    }

    pub fn from_parts(
        variables: impl IntoIterator<Item = (String, OsString)>,
        project_roots: Vec<PathBuf>,
    ) -> Self {
        Self {
            variables: variables
                .into_iter()
                .map(|(name, value)| (name.to_ascii_uppercase(), value))
                .collect(),
            project_roots,
        }
    }
}

pub fn discover_mcp_occurrences(
    catalog: &AgentDefinitionCatalog,
    environment: &McpDiscoveryEnvironment,
) -> McpDiscoveryResult {
    discover_mcp_occurrences_incremental(catalog, environment, &[])
}

pub fn discover_mcp_occurrences_incremental(
    catalog: &AgentDefinitionCatalog,
    environment: &McpDiscoveryEnvironment,
    cached_configs: &[McpConfigCacheEntry],
) -> McpDiscoveryResult {
    let cached_by_context = cached_configs
        .iter()
        .map(|entry| (cache_key(entry), entry))
        .collect::<HashMap<_, _>>();
    let mut contexts = Vec::new();
    let mut seen = HashSet::new();

    for definition in catalog.agents() {
        for location in &definition.mcp_config_locations {
            let scope = match location.scope {
                AssetScopeDefinition::User => AssetScope::User,
                AssetScopeDefinition::Project => AssetScope::Project,
            };
            for (config_path, project_root) in
                resolve_config_paths(&location.path, scope, environment)
            {
                push_context(
                    &mut contexts,
                    &mut seen,
                    &definition.id,
                    config_path,
                    scope,
                    project_root,
                    false,
                );
            }
            if definition.id == "claude-code"
                && scope == AssetScope::User
                && let Some(config_path) = expand_user_path(&location.path, &environment.variables)
            {
                for project_root in &environment.project_roots {
                    push_context(
                        &mut contexts,
                        &mut seen,
                        &definition.id,
                        config_path.clone(),
                        AssetScope::Project,
                        Some(project_root.clone()),
                        true,
                    );
                }
            }
        }
    }

    let mut occurrences = Vec::new();
    let mut findings = Vec::new();
    let mut config_cache = Vec::new();
    let mut reused_configs = 0;
    for context in contexts {
        let Ok(metadata) = fs::symlink_metadata(&context.config_path) else {
            continue;
        };
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            continue;
        }
        let size_bytes = metadata.len();
        let modified_unix_ms = modified_unix_ms(&metadata);
        let lookup_key = context.cache_key();
        let analysis = if let Some(cached) = cached_by_context.get(&lookup_key)
            && cached.size_bytes == size_bytes
            && cached.modified_unix_ms == modified_unix_ms
        {
            reused_configs += 1;
            McpConfigAnalysis {
                servers: cached.servers.clone(),
                finding: cached.finding.clone(),
            }
        } else if size_bytes > MAX_MCP_CONFIG_BYTES as u64 {
            failed_analysis(StaticValidity::Invalid, "MCP 配置超过 1 MiB 读取上限")
        } else {
            match fs::read(&context.config_path) {
                Ok(bytes) if bytes.len() as u64 == size_bytes => {
                    if context.claude_embedded_project {
                        parse_claude_project_config(
                            &bytes,
                            context.project_root.as_deref().expect("project context"),
                        )
                    } else {
                        parse_mcp_config(&context.agent_id, &bytes)
                    }
                }
                Ok(_) => failed_analysis(StaticValidity::Unknown, "MCP 配置在扫描期间发生变化"),
                Err(_) => failed_analysis(StaticValidity::Unknown, "MCP 配置无法读取"),
            }
        };

        let config_path = path_string(&context.config_path);
        let project_root = context.project_root.as_deref().map(path_string);
        occurrences.extend(
            analysis
                .servers
                .iter()
                .cloned()
                .map(|server| McpOccurrence {
                    agent_id: context.agent_id.clone(),
                    config_path: config_path.clone(),
                    scope: context.scope,
                    project_root: project_root.clone(),
                    server,
                }),
        );
        if let Some(finding) = analysis.finding.as_ref() {
            findings.push(McpSourceFinding {
                agent_id: context.agent_id.clone(),
                config_path: config_path.clone(),
                scope: context.scope,
                project_root: project_root.clone(),
                validity: finding.validity,
                detail: finding.detail.clone(),
            });
        }
        config_cache.push(McpConfigCacheEntry {
            agent_id: context.agent_id,
            config_path,
            scope: context.scope,
            project_root,
            size_bytes,
            modified_unix_ms,
            servers: analysis.servers,
            finding: analysis.finding,
        });
    }
    occurrences.sort_by(|left, right| {
        left.agent_id
            .cmp(&right.agent_id)
            .then_with(|| {
                path_key(Path::new(&left.config_path)).cmp(&path_key(Path::new(&right.config_path)))
            })
            .then_with(|| left.server.name.cmp(&right.server.name))
    });
    config_cache.sort_by_key(cache_key);
    McpDiscoveryResult {
        occurrences,
        findings,
        config_cache,
        reused_configs,
    }
}

struct DiscoveryContext {
    agent_id: String,
    config_path: PathBuf,
    scope: AssetScope,
    project_root: Option<PathBuf>,
    claude_embedded_project: bool,
}

impl DiscoveryContext {
    fn cache_key(&self) -> String {
        context_key(
            &self.agent_id,
            &self.config_path,
            self.scope,
            self.project_root.as_deref(),
        )
    }
}

fn push_context(
    contexts: &mut Vec<DiscoveryContext>,
    seen: &mut HashSet<String>,
    agent_id: &str,
    config_path: PathBuf,
    scope: AssetScope,
    project_root: Option<PathBuf>,
    claude_embedded_project: bool,
) {
    let key = context_key(agent_id, &config_path, scope, project_root.as_deref());
    if seen.insert(key) {
        contexts.push(DiscoveryContext {
            agent_id: agent_id.to_owned(),
            config_path,
            scope,
            project_root,
            claude_embedded_project,
        });
    }
}

fn cache_key(entry: &McpConfigCacheEntry) -> String {
    context_key(
        &entry.agent_id,
        Path::new(&entry.config_path),
        entry.scope,
        entry.project_root.as_deref().map(Path::new),
    )
}

fn context_key(
    agent_id: &str,
    config_path: &Path,
    scope: AssetScope,
    project_root: Option<&Path>,
) -> String {
    format!(
        "{}|{}|{}|{}",
        agent_id,
        scope.as_str(),
        path_key(config_path),
        project_root.map(path_key).unwrap_or_default()
    )
}

fn resolve_config_paths(
    configured_path: &str,
    scope: AssetScope,
    environment: &McpDiscoveryEnvironment,
) -> Vec<(PathBuf, Option<PathBuf>)> {
    match scope {
        AssetScope::User => expand_user_path(configured_path, &environment.variables)
            .into_iter()
            .map(|path| (path, None))
            .collect(),
        AssetScope::Project => environment
            .project_roots
            .iter()
            .map(|project_root| {
                (
                    append_definition_path(project_root.clone(), configured_path),
                    Some(project_root.clone()),
                )
            })
            .collect(),
    }
}

fn expand_user_path(
    configured_path: &str,
    variables: &HashMap<String, OsString>,
) -> Option<PathBuf> {
    if let Some(remainder) = configured_path.strip_prefix('%') {
        let variable_end = remainder.find('%')?;
        let variable_name = remainder[..variable_end].to_ascii_uppercase();
        let base = PathBuf::from(variables.get(&variable_name)?);
        Some(append_definition_path(base, &remainder[variable_end + 1..]))
    } else {
        Some(append_definition_path(PathBuf::new(), configured_path))
    }
}

fn append_definition_path(mut base: PathBuf, suffix: &str) -> PathBuf {
    for component in suffix.split(['\\', '/']).filter(|part| !part.is_empty()) {
        base.push(component);
    }
    base
}

fn parse_claude_project_config(bytes: &[u8], project_root: &Path) -> McpConfigAnalysis {
    if bytes.len() > MAX_MCP_CONFIG_BYTES {
        return failed_analysis(StaticValidity::Invalid, "MCP 配置超过 1 MiB 读取上限");
    }
    let Ok(body) = std::str::from_utf8(bytes) else {
        return failed_analysis(StaticValidity::Invalid, "MCP 配置不是有效 UTF-8");
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(body) else {
        return failed_analysis(StaticValidity::Invalid, "Claude MCP JSON 无法解析");
    };
    let project_key = path_key(project_root);
    let project = root
        .get("projects")
        .and_then(serde_json::Value::as_object)
        .and_then(|projects| {
            projects
                .iter()
                .find(|(path, _)| path_key(Path::new(path)) == project_key)
                .map(|(_, value)| value)
        });
    McpConfigAnalysis {
        servers: sanitize_servers(parse_json_server_map(
            project.and_then(|value| value.get("mcpServers")),
        )),
        finding: None,
    }
}

fn modified_unix_ms(metadata: &fs::Metadata) -> u64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_millis() as u64)
}

fn path_key(path: &Path) -> String {
    path.as_os_str()
        .to_string_lossy()
        .replace('/', "\\")
        .to_lowercase()
}

fn path_string(path: &Path) -> String {
    path.as_os_str().to_string_lossy().into_owned()
}

#[derive(Default)]
struct RawServer {
    transport_hint: Option<String>,
    command: Option<String>,
    endpoint: Option<String>,
    args: Vec<String>,
    environment_names: BTreeSet<String>,
    header_names: BTreeSet<String>,
}

pub fn parse_mcp_config(agent_id: &str, bytes: &[u8]) -> McpConfigAnalysis {
    if bytes.len() > MAX_MCP_CONFIG_BYTES {
        return failed_analysis(StaticValidity::Invalid, "MCP 配置超过 1 MiB 读取上限");
    }
    let Ok(body) = std::str::from_utf8(bytes) else {
        return failed_analysis(StaticValidity::Invalid, "MCP 配置不是有效 UTF-8");
    };

    let parsed = match agent_id {
        "claude-code" => parse_claude(body),
        "codex" => parse_codex(body),
        "opencode" => parse_opencode(body),
        _ => {
            return failed_analysis(
                StaticValidity::Unknown,
                "此 Agent 没有受支持的 MCP 配置解析器",
            );
        }
    };
    match parsed {
        Ok(raw_servers) => McpConfigAnalysis {
            servers: sanitize_servers(raw_servers),
            finding: None,
        },
        Err(detail) => failed_analysis(StaticValidity::Invalid, detail),
    }
}

fn failed_analysis(validity: StaticValidity, detail: impl Into<String>) -> McpConfigAnalysis {
    McpConfigAnalysis {
        servers: Vec::new(),
        finding: Some(McpConfigFinding {
            validity,
            detail: detail.into(),
        }),
    }
}

fn parse_claude(body: &str) -> Result<Vec<(String, RawServer)>, &'static str> {
    let root: serde_json::Value =
        serde_json::from_str(body).map_err(|_| "Claude MCP JSON 无法解析")?;
    Ok(parse_json_server_map(root.get("mcpServers")))
}

fn parse_codex(body: &str) -> Result<Vec<(String, RawServer)>, &'static str> {
    let root: toml::Value = toml::from_str(body).map_err(|_| "Codex MCP TOML 无法解析")?;
    let Some(servers) = root.get("mcp_servers").and_then(toml::Value::as_table) else {
        return Ok(Vec::new());
    };
    Ok(servers
        .iter()
        .map(|(name, value)| {
            let mut raw = RawServer::default();
            let table = value.as_table();
            raw.transport_hint = table
                .and_then(|item| item.get("transport"))
                .and_then(toml::Value::as_str)
                .map(str::to_owned);
            raw.command = table
                .and_then(|item| item.get("command"))
                .and_then(toml::Value::as_str)
                .map(str::to_owned);
            raw.endpoint = table
                .and_then(|item| item.get("url"))
                .and_then(toml::Value::as_str)
                .map(str::to_owned);
            raw.args = table
                .and_then(|item| item.get("args"))
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str)
                .map(str::to_owned)
                .collect();
            if let Some(env) = table
                .and_then(|item| item.get("env"))
                .and_then(toml::Value::as_table)
            {
                raw.environment_names.extend(env.keys().cloned());
            }
            if let Some(env_vars) = table
                .and_then(|item| item.get("env_vars"))
                .and_then(toml::Value::as_array)
            {
                raw.environment_names.extend(
                    env_vars
                        .iter()
                        .filter_map(toml::Value::as_str)
                        .map(str::to_owned),
                );
            }
            if let Some(token_name) = table
                .and_then(|item| item.get("bearer_token_env_var"))
                .and_then(toml::Value::as_str)
            {
                raw.environment_names.insert(token_name.to_owned());
            }
            if let Some(headers) = table
                .and_then(|item| item.get("http_headers"))
                .and_then(toml::Value::as_table)
            {
                raw.header_names.extend(headers.keys().cloned());
            }
            if let Some(headers) = table
                .and_then(|item| item.get("env_http_headers"))
                .and_then(toml::Value::as_table)
            {
                raw.header_names.extend(headers.keys().cloned());
                raw.environment_names.extend(
                    headers
                        .values()
                        .filter_map(toml::Value::as_str)
                        .map(str::to_owned),
                );
            }
            (name.clone(), raw)
        })
        .collect())
}

fn parse_opencode(body: &str) -> Result<Vec<(String, RawServer)>, &'static str> {
    let root: serde_json::Value =
        json5::from_str(body).map_err(|_| "OpenCode MCP JSON/JSONC 无法解析")?;
    let mcp = root.get("mcp");
    let server_map = mcp
        .and_then(|value| value.get("servers"))
        .or(mcp)
        .filter(|value| value.is_object());
    Ok(parse_json_server_map(server_map))
}

fn parse_json_server_map(value: Option<&serde_json::Value>) -> Vec<(String, RawServer)> {
    value
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.as_str() != "servers")
        .filter(|(_, value)| value.is_object())
        .map(|(name, value)| {
            let mut raw = RawServer {
                transport_hint: value
                    .get("type")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                ..RawServer::default()
            };
            match value.get("command") {
                Some(serde_json::Value::String(command)) => raw.command = Some(command.clone()),
                Some(serde_json::Value::Array(command)) => {
                    let mut parts = command.iter().filter_map(serde_json::Value::as_str);
                    raw.command = parts.next().map(str::to_owned);
                    raw.args.extend(parts.map(str::to_owned));
                }
                _ => {}
            }
            raw.args.extend(
                value
                    .get("args")
                    .and_then(serde_json::Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned),
            );
            raw.endpoint = value
                .get("url")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned);
            if let Some(env) = value
                .get("env")
                .or_else(|| value.get("environment"))
                .and_then(serde_json::Value::as_object)
            {
                raw.environment_names.extend(env.keys().cloned());
            }
            if let Some(headers) = value.get("headers").and_then(serde_json::Value::as_object) {
                raw.header_names.extend(headers.keys().cloned());
            }
            (name.clone(), raw)
        })
        .collect()
}

fn sanitize_servers(raw_servers: Vec<(String, RawServer)>) -> Vec<SanitizedMcpServer> {
    let mut servers = raw_servers
        .into_iter()
        .map(|(name, raw)| sanitize_server(name, raw))
        .collect::<Vec<_>>();
    servers.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.name.cmp(&right.name))
    });
    servers
}

fn sanitize_server(name: String, raw: RawServer) -> SanitizedMcpServer {
    let command = raw.command.as_deref().and_then(safe_command_name);
    let endpoint_result = raw.endpoint.as_deref().map(sanitize_url);
    let endpoint = endpoint_result
        .as_ref()
        .and_then(|value| value.clone().ok());
    let transport = determine_transport(
        raw.transport_hint.as_deref(),
        command.is_some(),
        raw.endpoint.is_some(),
    );
    let normalized_args = sanitize_args_for_identity(&raw.args);
    let redacted_argument_count =
        u32::try_from(normalized_args.iter().filter(|arg| arg.redacted).count())
            .unwrap_or(u32::MAX);
    let argument_count = u32::try_from(raw.args.len()).unwrap_or(u32::MAX);
    let environment_names = raw.environment_names.into_iter().collect::<Vec<_>>();
    let header_names = raw.header_names.into_iter().collect::<Vec<_>>();

    let (validity, validity_detail) = match transport {
        McpTransport::Stdio if command.is_none() => {
            (StaticValidity::Invalid, "stdio MCP 缺少有效 command")
        }
        McpTransport::StreamableHttp | McpTransport::Sse if endpoint_result.is_none() => {
            (StaticValidity::Invalid, "远程 MCP 缺少 URL")
        }
        McpTransport::StreamableHttp | McpTransport::Sse
            if endpoint_result.as_ref().is_some_and(|value| value.is_err()) =>
        {
            (StaticValidity::Invalid, "远程 MCP URL 无法安全解析")
        }
        McpTransport::Unknown => (StaticValidity::Warning, "MCP transport 未识别"),
        _ => (StaticValidity::Valid, "MCP 静态配置可解析"),
    };

    let fingerprint = (validity != StaticValidity::Invalid).then(|| {
        let mut normalized = BTreeMap::new();
        normalized.insert("name", name.trim().to_lowercase());
        normalized.insert("transport", transport.as_str().to_owned());
        normalized.insert("command", command.clone().unwrap_or_default());
        normalized.insert("endpoint", endpoint.clone().unwrap_or_default());
        normalized.insert(
            "args",
            normalized_args
                .iter()
                .map(|arg| arg.value.as_str())
                .collect::<Vec<_>>()
                .join("\u{1f}"),
        );
        normalized.insert("environment", environment_names.join("\u{1f}"));
        normalized.insert("headers", header_names.join("\u{1f}"));
        let encoded = serde_json::to_vec(&normalized).expect("safe normalized map serializes");
        format!("{:x}", Sha256::digest(encoded))
    });

    SanitizedMcpServer {
        name,
        transport,
        command,
        endpoint,
        environment_names,
        header_names,
        argument_count,
        redacted_argument_count,
        fingerprint,
        validity,
        validity_detail: validity_detail.to_owned(),
    }
}

fn safe_command_name(command: &str) -> Option<String> {
    let command = command.trim();
    let executable = match command.chars().next() {
        Some(quote @ ('"' | '\'')) => command[1..]
            .split_once(quote)
            .map_or(command, |(value, _)| value),
        Some(_) => command.split_whitespace().next().unwrap_or(command),
        None => return None,
    };
    Path::new(executable)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
}

fn sanitize_url(raw: &str) -> Result<String, ()> {
    let mut url = Url::parse(raw).map_err(|_| ())?;
    url.set_username("").map_err(|_| ())?;
    url.set_password(None).map_err(|_| ())?;
    url.set_query(None);
    url.set_fragment(None);
    Ok(url.to_string())
}

fn determine_transport(hint: Option<&str>, has_command: bool, has_url: bool) -> McpTransport {
    match hint.map(str::to_ascii_lowercase).as_deref() {
        Some("stdio" | "local") => McpTransport::Stdio,
        Some("sse") => McpTransport::Sse,
        Some("http" | "streamable-http" | "remote") => McpTransport::StreamableHttp,
        Some(_) => McpTransport::Unknown,
        None if has_command => McpTransport::Stdio,
        None if has_url => McpTransport::StreamableHttp,
        None => McpTransport::Unknown,
    }
}

struct SanitizedArgument {
    value: String,
    redacted: bool,
}

fn sanitize_args_for_identity(args: &[String]) -> Vec<SanitizedArgument> {
    let mut previous_was_secret_flag = false;
    args.iter()
        .map(|arg| {
            let lower = arg.to_ascii_lowercase();
            let secret_flag = is_secret_key(&lower);
            let inline_secret = lower
                .split_once('=')
                .is_some_and(|(key, _)| is_secret_key(key));
            let redacted = previous_was_secret_flag || inline_secret;
            previous_was_secret_flag = secret_flag && !inline_secret;
            if redacted {
                SanitizedArgument {
                    value: "<redacted>".to_owned(),
                    redacted: true,
                }
            } else if Url::parse(arg).is_ok() {
                SanitizedArgument {
                    value: sanitize_url(arg).unwrap_or_else(|_| "<invalid-url>".to_owned()),
                    redacted: false,
                }
            } else {
                SanitizedArgument {
                    value: arg.clone(),
                    redacted: false,
                }
            }
        })
        .collect()
}

fn is_secret_key(value: &str) -> bool {
    let normalized = value
        .trim_start_matches('-')
        .replace(['_', '.'], "-")
        .to_ascii_lowercase();
    [
        "token",
        "password",
        "passwd",
        "secret",
        "api-key",
        "apikey",
        "auth",
        "authorization",
        "credential",
        "bearer",
        "private-key",
        "access-key",
        "client-secret",
    ]
    .iter()
    .any(|marker| normalized == *marker || normalized.ends_with(&format!("-{marker}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANARY: &str = "AGENT_SHOW_SECRET_CANARY_6ff1e5";

    #[test]
    fn parses_and_sanitizes_all_supported_dialects() {
        let cases = [
            (
                "claude-code",
                format!(
                    r#"{{"mcpServers":{{"local":{{"command":"C:\\tools\\server.exe","args":["--token","{CANARY}"],"env":{{"API_TOKEN":"{CANARY}"}}}}}}}}"#
                ),
                McpTransport::Stdio,
            ),
            (
                "codex",
                format!(
                    r#"[mcp_servers.remote]
url = "https://user:{CANARY}@example.com/mcp?token={CANARY}#secret"
bearer_token_env_var = "MCP_TOKEN"
http_headers = {{ Authorization = "{CANARY}" }}
"#
                ),
                McpTransport::StreamableHttp,
            ),
            (
                "opencode",
                format!(
                    r#"{{
// JSONC fixture
mcp: {{ servers: {{ docs: {{
type: "remote",
url: "https://example.com/docs?key={CANARY}",
headers: {{ Authorization: "{CANARY}" }},
}}, }}, }},
}}"#
                ),
                McpTransport::StreamableHttp,
            ),
        ];

        for (agent_id, body, transport) in cases {
            let analysis = parse_mcp_config(agent_id, body.as_bytes());
            assert_eq!(analysis.servers.len(), 1);
            assert_eq!(analysis.servers[0].transport, transport);
            let visible = format!(
                "{analysis:?} {}",
                serde_json::to_string(&analysis).expect("serialize safe analysis")
            );
            assert!(!visible.contains(CANARY), "{agent_id} leaked canary");
        }
    }

    #[test]
    fn malformed_and_oversized_inputs_return_sanitized_findings() {
        let malformed = format!(r#"{{"mcpServers": "{CANARY}""#);
        let analysis = parse_mcp_config("claude-code", malformed.as_bytes());
        let visible = format!(
            "{analysis:?} {}",
            serde_json::to_string(&analysis).expect("serialize finding")
        );
        assert!(analysis.finding.is_some());
        assert!(!visible.contains(CANARY));

        let oversized = vec![b'x'; MAX_MCP_CONFIG_BYTES + 1];
        let analysis = parse_mcp_config("codex", &oversized);
        assert_eq!(
            analysis.finding.expect("size finding").validity,
            StaticValidity::Invalid
        );
    }

    #[test]
    fn url_and_argument_sanitization_keep_only_safe_summary() {
        let body = format!(
            r#"{{"mcpServers":{{"remote":{{
"type":"sse",
"url":"https://alice:{CANARY}@example.com/mcp?api_key={CANARY}#frag",
"args":["--client-secret={CANARY}","--safe","package-name"],
"headers":{{"X-Key":"{CANARY}"}}
}}}}}}"#
        );
        let server = parse_mcp_config("claude-code", body.as_bytes())
            .servers
            .pop()
            .expect("server");
        assert_eq!(server.transport, McpTransport::Sse);
        assert_eq!(server.endpoint.as_deref(), Some("https://example.com/mcp"));
        assert_eq!(server.argument_count, 3);
        assert_eq!(server.redacted_argument_count, 1);
        assert_eq!(server.header_names, ["X-Key"]);
        assert!(!format!("{server:?}").contains(CANARY));
    }

    #[test]
    fn command_summary_never_exposes_embedded_shell_arguments() {
        let body = format!(
            r#"{{"mcpServers":{{"unsafe-command":{{
"command":"C:\\tools\\server.exe --token {CANARY}"
}}}}}}"#
        );
        let server = parse_mcp_config("claude-code", body.as_bytes())
            .servers
            .pop()
            .expect("server");
        assert_eq!(server.command.as_deref(), Some("server.exe"));
        assert!(!format!("{server:?}").contains(CANARY));
    }
}
