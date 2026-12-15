use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use uuid::Uuid;

use crate::core::error::CommandError;
use crate::core::format::ByteSizeParser;

/// Lifecycle state of a container reported by Docker or nerdctl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContainerState {
    Running,
    Exited,
    Paused,
    Created,
    Restarting,
    Removing,
    Dead,
    #[default]
    Unknown,
}

impl ContainerState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Exited => "Exited",
            Self::Paused => "Paused",
            Self::Created => "Created",
            Self::Restarting => "Restarting",
            Self::Removing => "Removing",
            Self::Dead => "Dead",
            Self::Unknown => "Unknown",
        }
    }
}

impl<'de> Deserialize<'de> for ContainerState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Option::<String>::deserialize(deserializer)?.unwrap_or_default();
        Ok(match raw.trim().to_ascii_lowercase().as_str() {
            "running" => Self::Running,
            "exited" => Self::Exited,
            "paused" => Self::Paused,
            "created" => Self::Created,
            "restarting" => Self::Restarting,
            "removing" => Self::Removing,
            "dead" => Self::Dead,
            _ => Self::Unknown,
        })
    }
}

/// Published host-to-container port mapping parsed from `Ports`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublishedPort {
    pub id: String,
    pub host_ip: Option<String>,
    pub host_port: u16,
    pub container_port: u16,
    pub proto: String,
}

impl PublishedPort {
    pub fn new(
        host_ip: Option<String>,
        host_port: u16,
        container_port: u16,
        proto: impl Into<String>,
    ) -> Self {
        let normalized_proto = proto.into().trim().to_ascii_lowercase();
        let effective_proto = if normalized_proto.is_empty() {
            "tcp".to_string()
        } else {
            normalized_proto
        };
        let ip_part = host_ip.as_deref().unwrap_or("");
        let id = format!("{ip_part}:{host_port}->{container_port}/{effective_proto}");
        Self {
            id,
            host_ip,
            host_port,
            container_port,
            proto: effective_proto,
        }
    }

    pub fn browser_url(&self) -> Option<String> {
        if self.host_port > 0 {
            Some(format!("http://localhost:{}", self.host_port))
        } else {
            None
        }
    }

    pub fn label(&self) -> String {
        if self.proto.is_empty() || self.proto.eq_ignore_ascii_case("tcp") {
            format!("{}:{}", self.host_port, self.container_port)
        } else {
            format!("{}:{}/{}", self.host_port, self.container_port, self.proto)
        }
    }

    /// Parses Docker `Ports` strings such as `"0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 443/tcp"`.
    pub fn parse(ports_raw: &str) -> Vec<Self> {
        if ports_raw.trim().is_empty() {
            return Vec::new();
        }

        let mut results = Vec::new();
        let mut seen_ids = HashSet::new();

        for segment in ports_raw.split(',') {
            let trimmed = segment.trim();
            let Some((host_side, container_side)) = trimmed.split_once("->") else {
                continue;
            };
            let host_side = host_side.trim();
            let container_side = container_side.trim();

            let (container_port_str, proto) = match container_side.split_once('/') {
                Some((p, pr)) => (p, pr),
                None => (container_side, "tcp"),
            };

            let Ok(container_port) = container_port_str.parse::<u16>() else {
                continue;
            };
            if container_port == 0 {
                continue;
            }

            let (host_ip, host_port_str) = match host_side.rfind(':') {
                Some(colon_idx) => {
                    let raw_ip = host_side[..colon_idx].trim();
                    let ip = if raw_ip.is_empty() || raw_ip == "*" {
                        None
                    } else {
                        Some(raw_ip.to_string())
                    };
                    (ip, host_side[colon_idx + 1..].trim())
                }
                None => (None, host_side),
            };

            let Ok(host_port) = host_port_str.parse::<u16>() else {
                continue;
            };
            if host_port == 0 {
                continue;
            }

            let port = Self::new(host_ip, host_port, container_port, proto);
            if seen_ids.insert(port.id.clone()) {
                results.push(port);
            }
        }

        results
    }
}

/// Container summary decoded from `docker ps -a --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    pub id: String,
    pub names: String,
    pub image: String,
    pub state: ContainerState,
    pub status: String,
    pub ports_raw: String,
    pub published_ports: Vec<PublishedPort>,
    pub labels: HashMap<String, String>,
    pub created_at: String,
}

impl Container {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            names: String::new(),
            image: String::new(),
            state: ContainerState::Unknown,
            status: String::new(),
            ports_raw: String::new(),
            published_ports: Vec::new(),
            labels: HashMap::new(),
            created_at: String::new(),
        }
    }

    pub fn display_name(&self) -> String {
        let first = self.names.split(',').next().unwrap_or(&self.names);
        let trimmed = first.trim();
        let without_slash = trimmed.strip_prefix('/').unwrap_or(trimmed);
        if without_slash.is_empty() {
            self.id.chars().take(12).collect()
        } else {
            without_slash.to_string()
        }
    }

    pub fn compose_project(&self) -> Option<&str> {
        self.labels
            .get("com.docker.compose.project")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    }

    pub fn is_running(&self) -> bool {
        self.state == ContainerState::Running
    }

    pub fn is_paused(&self) -> bool {
        self.state == ContainerState::Paused
    }

    /// Returns published ports with browser URLs, deduplicated by display label while preserving order.
    pub fn unique_browser_ports(&self) -> Vec<&PublishedPort> {
        let mut seen = HashSet::new();
        self.published_ports
            .iter()
            .filter(|p| p.browser_url().is_some() && seen.insert(p.label()))
            .collect()
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawLabels {
    Map(HashMap<String, String>),
    Csv(String),
}

#[derive(Deserialize)]
struct RawContainer {
    #[serde(rename = "ID")]
    id: Option<String>,
    #[serde(rename = "Names")]
    names: Option<String>,
    #[serde(rename = "Image")]
    image: Option<String>,
    #[serde(rename = "State")]
    state: Option<ContainerState>,
    #[serde(rename = "Status")]
    status: Option<String>,
    #[serde(rename = "Ports")]
    ports: Option<String>,
    #[serde(rename = "Labels")]
    labels: Option<RawLabels>,
    #[serde(rename = "CreatedAt")]
    created_at: Option<String>,
}

impl<'de> Deserialize<'de> for Container {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawContainer::deserialize(deserializer)?;
        let id = raw.id.unwrap_or_default().trim().to_string();
        if id.is_empty() {
            return Err(serde::de::Error::custom("Container ID must not be empty."));
        }
        let ports_raw = raw.ports.unwrap_or_default();
        let published_ports = PublishedPort::parse(&ports_raw);
        let labels = match raw.labels {
            Some(RawLabels::Map(map)) => map,
            Some(RawLabels::Csv(csv)) => parse_comma_separated_labels(&csv),
            None => HashMap::new(),
        };

        Ok(Self {
            id,
            names: raw.names.unwrap_or_default(),
            image: raw.image.unwrap_or_default(),
            state: raw.state.unwrap_or(ContainerState::Unknown),
            status: raw.status.unwrap_or_default(),
            ports_raw,
            published_ports,
            labels,
            created_at: raw.created_at.unwrap_or_default(),
        })
    }
}

fn parse_comma_separated_labels(raw: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();
    if raw.trim().is_empty() {
        return result;
    }
    for pair in raw.split(',') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if !key.is_empty() {
            result.insert(key.to_string(), value.to_string());
        }
    }
    result
}

/// Live resource snapshot decoded from `docker stats --no-stream --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerStats {
    pub container_id: String,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_usage_bytes: i64,
    pub mem_limit_bytes: i64,
    pub mem_usage_raw: String,
    pub mem_percent: f64,
    pub net_io: String,
    pub block_io: String,
    pub pids: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Deserialize)]
struct RawContainerStats {
    #[serde(rename = "ID")]
    id: Option<String>,
    #[serde(rename = "Container")]
    container: Option<String>,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "CPUPerc")]
    cpu_perc: Option<String>,
    #[serde(rename = "MemUsage")]
    mem_usage: Option<String>,
    #[serde(rename = "MemPerc")]
    mem_perc: Option<String>,
    #[serde(rename = "NetIO")]
    net_io: Option<String>,
    #[serde(rename = "BlockIO")]
    block_io: Option<String>,
    #[serde(rename = "PIDs")]
    pids: Option<String>,
    timestamp: Option<DateTime<Utc>>,
}

impl<'de> Deserialize<'de> for ContainerStats {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawContainerStats::deserialize(deserializer)?;
        let container_id = raw
            .id
            .or(raw.container)
            .unwrap_or_default()
            .trim()
            .to_string();
        if container_id.is_empty() {
            return Err(serde::de::Error::custom(
                "ContainerStats ID/Container must not be empty.",
            ));
        }

        let cpu_percent = parse_percent(raw.cpu_perc.as_deref().unwrap_or(""));
        let mem_usage_raw = raw.mem_usage.unwrap_or_default();
        let (mem_usage_bytes, mem_limit_bytes) = parse_memory_usage(&mem_usage_raw);
        let mem_percent = parse_percent(raw.mem_perc.as_deref().unwrap_or(""));

        Ok(Self {
            container_id,
            name: raw.name.unwrap_or_default(),
            cpu_percent,
            mem_usage_bytes,
            mem_limit_bytes,
            mem_usage_raw,
            mem_percent,
            net_io: raw.net_io.unwrap_or_default(),
            block_io: raw.block_io.unwrap_or_default(),
            pids: raw.pids.unwrap_or_default(),
            timestamp: raw.timestamp.unwrap_or_else(Utc::now),
        })
    }
}

fn parse_percent(raw: &str) -> f64 {
    raw.trim()
        .replace('%', "")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

fn parse_memory_usage(raw: &str) -> (i64, i64) {
    let Some((used_raw, limit_raw)) = raw.split_once('/') else {
        return (0, 0);
    };
    let used = ByteSizeParser::parse_bytes(used_raw.trim()).unwrap_or(0);
    let limit = ByteSizeParser::parse_bytes(limit_raw.trim()).unwrap_or(0);
    (used, limit)
}

static URL_CREDENTIAL_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"://[^/\s@:]*:[^/\s@]*@").expect("valid URL credential regex"));

/// Environment variable entry parsed from `docker inspect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerEnvVar {
    pub id: String,
    pub key: String,
    pub value: String,
}

impl ContainerEnvVar {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        Self {
            id: key.clone(),
            key,
            value: value.into(),
        }
    }

    pub fn with_id(
        id: impl Into<String>,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            value: value.into(),
        }
    }

    /// True when the key name suggests a credential, or the value embeds URL credentials (`scheme://user:pass@host`).
    pub fn is_secret(&self) -> bool {
        let upper = self.key.to_ascii_uppercase();
        let key_is_secret = upper != "PWD"
            && upper != "OLDPWD"
            && ["PASS", "PWD", "SECRET", "TOKEN", "KEY", "CREDENTIAL", "AUTH"]
                .iter()
                .any(|needle| upper.contains(needle));

        key_is_secret || URL_CREDENTIAL_PATTERN.is_match(&self.value)
    }
}

/// Bind/volume mount entry parsed from `docker inspect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerMount {
    pub id: String,
    pub mount_type: String,
    pub source: String,
    pub destination: String,
    pub read_only: bool,
}

/// Attached container network details parsed from `docker inspect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerNetwork {
    pub id: String,
    pub name: String,
    pub ip_address: String,
    pub gateway: String,
}

/// Detailed container inspection metadata from `docker inspect <id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerInspectInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub created: String,
    pub env: Vec<ContainerEnvVar>,
    pub mounts: Vec<ContainerMount>,
    pub ports: Vec<String>,
    pub networks: Vec<ContainerNetwork>,
    pub labels: HashMap<String, String>,
}

#[derive(Deserialize)]
struct RawInspectContainer {
    #[serde(rename = "Id")]
    id: Option<String>,
    #[serde(rename = "ID")]
    capital_id: Option<String>,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "Image")]
    image: Option<String>,
    #[serde(rename = "Created")]
    created: Option<String>,
    #[serde(rename = "Config")]
    config: Option<RawInspectConfig>,
    #[serde(rename = "Mounts")]
    mounts: Option<Vec<RawInspectMount>>,
    #[serde(rename = "NetworkSettings")]
    network_settings: Option<RawNetworkSettings>,
}

#[derive(Deserialize)]
struct RawInspectConfig {
    #[serde(rename = "Image")]
    image: Option<String>,
    #[serde(rename = "Env")]
    env: Option<Vec<String>>,
    #[serde(rename = "Labels")]
    labels: Option<HashMap<String, String>>,
}

#[derive(Deserialize)]
struct RawInspectMount {
    #[serde(rename = "Type")]
    mount_type: Option<String>,
    #[serde(rename = "Source")]
    source: Option<String>,
    #[serde(rename = "Destination")]
    destination: Option<String>,
    #[serde(rename = "RW")]
    rw: Option<bool>,
    #[serde(rename = "ReadOnly")]
    read_only: Option<bool>,
    #[serde(rename = "Mode")]
    mode: Option<String>,
}

#[derive(Deserialize)]
struct RawNetworkSettings {
    #[serde(rename = "Ports")]
    ports: Option<BTreeMap<String, Option<Vec<RawPortBinding>>>>,
    #[serde(rename = "Networks")]
    networks: Option<BTreeMap<String, RawInspectNetwork>>,
}

#[derive(Deserialize)]
struct RawPortBinding {
    #[serde(rename = "HostIp")]
    host_ip: Option<String>,
    #[serde(rename = "HostPort")]
    host_port: Option<String>,
}

#[derive(Deserialize)]
struct RawInspectNetwork {
    #[serde(rename = "NetworkID")]
    network_id: Option<String>,
    #[serde(rename = "IPAddress")]
    ip_address: Option<String>,
    #[serde(rename = "Gateway")]
    gateway: Option<String>,
}

impl ContainerInspectInfo {
    pub fn parse(json: &str) -> Result<Self, CommandError> {
        let trimmed = json.trim();
        if trimmed.is_empty() {
            return Err(CommandError::InvalidOutput {
                detail: "Empty container inspect output.".to_string(),
            });
        }

        let raw_object: RawInspectContainer = if trimmed.starts_with('[') {
            let mut list: Vec<RawInspectContainer> =
                serde_json::from_str(trimmed).map_err(|e| CommandError::InvalidOutput {
                    detail: e.to_string(),
                })?;
            if list.is_empty() {
                return Err(CommandError::InvalidOutput {
                    detail: "Container inspect array was empty.".to_string(),
                });
            }
            list.remove(0)
        } else {
            serde_json::from_str(trimmed).map_err(|e| CommandError::InvalidOutput {
                detail: e.to_string(),
            })?
        };

        let raw_id = raw_object
            .id
            .or(raw_object.capital_id)
            .unwrap_or_default()
            .trim()
            .to_string();
        if raw_id.is_empty() {
            return Err(CommandError::InvalidOutput {
                detail: "Container inspect output missing Id.".to_string(),
            });
        }

        let raw_name = raw_object.name.unwrap_or_default();
        let clean_name = raw_name.strip_prefix('/').unwrap_or(&raw_name).to_string();

        let mut seen_env_ids = HashSet::new();
        let env_vars = raw_object
            .config
            .as_ref()
            .and_then(|c| c.env.as_ref())
            .map(|entries| {
                entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| {
                        let (key, value) = match entry.split_once('=') {
                            Some((k, v)) => (k.to_string(), v.to_string()),
                            None => (entry.clone(), String::new()),
                        };
                        let unique_id = if seen_env_ids.insert(key.clone()) {
                            key.clone()
                        } else {
                            format!("{key}#{index}")
                        };
                        ContainerEnvVar::with_id(unique_id, key, value)
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mounts = raw_object
            .mounts
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(index, m)| {
                let mount_type = m.mount_type.unwrap_or_default();
                let source = m.source.unwrap_or_default();
                let destination = m.destination.unwrap_or_default();
                let read_only = if let Some(rw) = m.rw {
                    !rw
                } else if let Some(ro) = m.read_only {
                    ro
                } else {
                    m.mode
                        .as_deref()
                        .unwrap_or("")
                        .split(',')
                        .any(|part| part == "ro")
                };
                ContainerMount {
                    id: format!("{index}:{mount_type}:{source}->{destination}"),
                    mount_type,
                    source,
                    destination,
                    read_only,
                }
            })
            .collect();

        let mut ports = Vec::new();
        if let Some(port_map) = raw_object
            .network_settings
            .as_ref()
            .and_then(|ns| ns.ports.as_ref())
        {
            for (container_port, bindings) in port_map {
                if let Some(entries) = bindings
                    && !entries.is_empty()
                {
                    for binding in entries {
                        let host_ip = binding.host_ip.as_deref().unwrap_or("0.0.0.0");
                        let host_port = binding.host_port.as_deref().unwrap_or("");
                        if host_port.is_empty() {
                            ports.push(container_port.clone());
                        } else {
                            ports.push(format!("{host_ip}:{host_port}->{container_port}"));
                        }
                    }
                } else {
                    ports.push(container_port.clone());
                }
            }
        }

        let mut networks = Vec::new();
        if let Some(net_map) = raw_object
            .network_settings
            .as_ref()
            .and_then(|ns| ns.networks.as_ref())
        {
            for (net_name, net) in net_map {
                let net_id = net
                    .network_id
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(net_name)
                    .to_string();
                networks.push(ContainerNetwork {
                    id: net_id,
                    name: net_name.clone(),
                    ip_address: net.ip_address.clone().unwrap_or_default(),
                    gateway: net.gateway.clone().unwrap_or_default(),
                });
            }
        }

        let config = raw_object.config;
        let image = config
            .as_ref()
            .and_then(|c| c.image.clone())
            .or(raw_object.image)
            .unwrap_or_default();
        let labels = config.and_then(|c| c.labels).unwrap_or_default();

        Ok(Self {
            id: raw_id,
            name: clean_name,
            image,
            created: raw_object.created.unwrap_or_default(),
            env: env_vars,
            mounts,
            ports,
            networks,
            labels,
        })
    }
}

/// Restart policy options for `docker run --restart`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RestartPolicy {
    #[default]
    No,
    Always,
    UnlessStopped,
    OnFailure,
}

impl RestartPolicy {
    pub const ALL: [RestartPolicy; 4] = [
        Self::No,
        Self::Always,
        Self::UnlessStopped,
        Self::OnFailure,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Always => "always",
            Self::UnlessStopped => "unless-stopped",
            Self::OnFailure => "on-failure",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortMappingEntry {
    pub id: Uuid,
    pub host_port: String,
    pub container_port: String,
}

impl PortMappingEntry {
    pub fn new(host_port: impl Into<String>, container_port: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            host_port: host_port.into(),
            container_port: container_port.into(),
        }
    }
}

impl Default for PortMappingEntry {
    fn default() -> Self {
        Self::new("", "")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvVarEntry {
    pub id: Uuid,
    pub key: String,
    pub value: String,
}

impl EnvVarEntry {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            key: key.into(),
            value: value.into(),
        }
    }
}

impl Default for EnvVarEntry {
    fn default() -> Self {
        Self::new("", "")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeMountEntry {
    pub id: Uuid,
    pub host_path: String,
    pub container_path: String,
    pub read_only: bool,
}

impl VolumeMountEntry {
    pub fn new(
        host_path: impl Into<String>,
        container_path: impl Into<String>,
        read_only: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            host_path: host_path.into(),
            container_path: container_path.into(),
            read_only,
        }
    }
}

impl Default for VolumeMountEntry {
    fn default() -> Self {
        Self::new("", "", false)
    }
}

static CONTAINER_NAME_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9][a-zA-Z0-9_.-]*$").expect("valid container name regex"));

/// Form model and CLI argument builder for running a new container from an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunContainerConfig {
    pub image: String,
    pub name: String,
    pub port_mappings: Vec<PortMappingEntry>,
    pub env_vars: Vec<EnvVarEntry>,
    pub volume_mounts: Vec<VolumeMountEntry>,
    pub restart_policy: RestartPolicy,
    pub auto_remove: bool,
    pub detached: bool,
}

impl Default for RunContainerConfig {
    fn default() -> Self {
        Self {
            image: String::new(),
            name: String::new(),
            port_mappings: Vec::new(),
            env_vars: Vec::new(),
            volume_mounts: Vec::new(),
            restart_policy: RestartPolicy::No,
            auto_remove: false,
            detached: true,
        }
    }
}

impl RunContainerConfig {
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.image.trim().is_empty() {
            errors.push("Image reference is required.".to_string());
        }

        let trimmed_name = self.name.trim();
        if !trimmed_name.is_empty() && !CONTAINER_NAME_PATTERN.is_match(trimmed_name) {
            errors.push(
                "Container name must start with a letter or digit and contain only letters, digits, '_', '.', or '-'."
                    .to_string(),
            );
        }

        for mapping in &self.port_mappings {
            let host = mapping.host_port.trim();
            let container = mapping.container_port.trim();
            if host.is_empty() && container.is_empty() {
                continue;
            }
            let valid_host = host.parse::<u16>().ok().filter(|&p| p >= 1).is_some();
            let valid_container = container.parse::<u16>().ok().filter(|&p| p >= 1).is_some();
            if !valid_host || !valid_container {
                errors.push(format!(
                    "Port mapping '{host}:{container}' must use valid port numbers between 1 and 65535."
                ));
            }
        }

        for env in &self.env_vars {
            let key = env.key.trim();
            if key.is_empty() && env.value.is_empty() {
                continue;
            }
            if key.is_empty() || key.contains('=') || key.chars().any(char::is_whitespace) {
                errors.push(format!(
                    "Environment variable key '{}' must be non-empty and cannot contain '=' or whitespace.",
                    env.key
                ));
            }
        }

        for mount in &self.volume_mounts {
            let host = mount.host_path.trim();
            let container = mount.container_path.trim();
            if host.is_empty() && container.is_empty() {
                continue;
            }
            if host.is_empty() || container.is_empty() {
                errors.push(
                    "Volume mount requires both a host path and a container path.".to_string(),
                );
            }
        }

        if self.auto_remove && self.restart_policy != RestartPolicy::No {
            errors.push(
                "Cannot enable auto-remove (--rm) together with a restart policy.".to_string(),
            );
        }

        errors
    }

    pub fn build_run_arguments(&self) -> Vec<String> {
        let mut args = vec!["run".to_string()];
        if self.detached {
            args.push("-d".to_string());
        }

        let trimmed_name = self.name.trim();
        if !trimmed_name.is_empty() {
            args.push("--name".to_string());
            args.push(trimmed_name.to_string());
        }

        for mapping in &self.port_mappings {
            let host = mapping.host_port.trim();
            let container = mapping.container_port.trim();
            if host.is_empty() || container.is_empty() {
                continue;
            }
            args.push("-p".to_string());
            args.push(format!("{host}:{container}"));
        }

        for env in &self.env_vars {
            let key = env.key.trim();
            if key.is_empty() {
                continue;
            }
            args.push("-e".to_string());
            args.push(format!("{key}={}", env.value));
        }

        for mount in &self.volume_mounts {
            let host = mount.host_path.trim();
            let container = mount.container_path.trim();
            if host.is_empty() || container.is_empty() {
                continue;
            }
            let spec = if mount.read_only {
                format!("{host}:{container}:ro")
            } else {
                format!("{host}:{container}")
            };
            args.push("-v".to_string());
            args.push(spec);
        }

        if self.restart_policy != RestartPolicy::No {
            args.push("--restart".to_string());
            args.push(self.restart_policy.as_str().to_string());
        }

        if self.auto_remove {
            args.push("--rm".to_string());
        }

        args.push(self.image.trim().to_string());
        args
    }

    pub fn command_preview(&self, context: Option<&str>) -> String {
        let mut tokens = vec!["docker".to_string()];
        if let Some(ctx) = context.map(str::trim).filter(|s| !s.is_empty()) {
            tokens.push("--context".to_string());
            tokens.push(ctx.to_string());
        }
        tokens.extend(self.build_run_arguments());
        tokens
            .into_iter()
            .map(|t| preview_token(&t))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn preview_token(token: &str) -> String {
    if !token
        .chars()
        .any(|c| c.is_whitespace() || c == '\'' || c == '"')
    {
        return token.to_string();
    }
    let escaped = token.replace('\'', "'\\''");
    format!("'{escaped}'")
}
