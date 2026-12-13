use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Deserializer};

use crate::core::error::CommandError;
use crate::core::format::ByteSizeParser;

/// Container image summary decoded from `docker images --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DockerImage {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub size: String,
    pub created_since: String,
    pub in_use: bool,
}

impl DockerImage {
    pub fn new(
        id: impl Into<String>,
        repository: impl Into<String>,
        tag: impl Into<String>,
        size: impl Into<String>,
        created_since: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            repository: repository.into(),
            tag: tag.into(),
            size: size.into(),
            created_since: created_since.into(),
            in_use: false,
        }
    }

    pub fn is_dangling(&self) -> bool {
        self.repository == "<none>" && self.tag == "<none>"
    }

    pub fn short_id(&self) -> String {
        let stripped = self.id.strip_prefix("sha256:").unwrap_or(&self.id);
        stripped.chars().take(12).collect()
    }

    /// What `rmi` should target: `repo:tag` only when both are real.
    pub fn removal_reference(&self) -> String {
        let has_tag =
            self.repository != "<none>" && !self.tag.is_empty() && self.tag != "<none>";
        if has_tag {
            format!("{}:{}", self.repository, self.tag)
        } else {
            self.id.clone()
        }
    }

    pub fn display_reference(&self) -> String {
        if self.is_dangling() {
            return self.short_id();
        }
        if self.tag.is_empty() || self.tag == "<none>" {
            return self.repository.clone();
        }
        format!("{}:{}", self.repository, self.tag)
    }

    /// Unique per list row: one image ID can appear once per tag.
    pub fn row_key(&self) -> String {
        format!("{}|{}", self.display_reference(), self.id)
    }
}

#[derive(Deserialize)]
struct RawDockerImage {
    #[serde(rename = "ID")]
    id: Option<String>,
    #[serde(rename = "Repository")]
    repository: Option<String>,
    #[serde(rename = "Tag")]
    tag: Option<String>,
    #[serde(rename = "Size")]
    size: Option<String>,
    #[serde(rename = "CreatedSince")]
    created_since: Option<String>,
    #[serde(rename = "inUse")]
    in_use: Option<bool>,
}

impl<'de> Deserialize<'de> for DockerImage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawDockerImage::deserialize(deserializer)?;
        let id = raw.id.unwrap_or_default().trim().to_string();
        if id.is_empty() {
            return Err(serde::de::Error::custom(
                "DockerImage ID must not be empty.",
            ));
        }

        Ok(Self {
            id,
            repository: raw.repository.unwrap_or_else(|| "<none>".to_string()),
            tag: raw.tag.unwrap_or_else(|| "<none>".to_string()),
            size: raw.size.unwrap_or_default(),
            created_since: raw.created_since.unwrap_or_default(),
            in_use: raw.in_use.unwrap_or(false),
        })
    }
}

/// Volume summary decoded from `volume ls --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
pub struct DockerVolume {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Driver")]
    pub driver: String,
    #[serde(skip)]
    pub in_use: bool,
}

impl DockerVolume {
    pub fn new(name: impl Into<String>, driver: impl Into<String>, in_use: bool) -> Self {
        Self {
            name: name.into(),
            driver: driver.into(),
            in_use,
        }
    }
}

/// Layer history row decoded from `docker history <id> --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageHistoryLayer {
    pub id: String,
    pub created_by: String,
    pub created_since: String,
    pub size: String,
    pub comment: String,
}

#[derive(Deserialize)]
struct RawImageHistoryLayer {
    #[serde(rename = "ID")]
    id: Option<String>,
    #[serde(rename = "CreatedBy")]
    created_by: Option<String>,
    #[serde(rename = "CreatedSince")]
    created_since: Option<String>,
    #[serde(rename = "Size")]
    size: Option<String>,
    #[serde(rename = "Comment")]
    comment: Option<String>,
}

impl<'de> Deserialize<'de> for ImageHistoryLayer {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawImageHistoryLayer::deserialize(deserializer)?;
        Ok(Self {
            id: raw.id.unwrap_or_default(),
            created_by: raw.created_by.unwrap_or_default(),
            created_since: raw.created_since.unwrap_or_default(),
            size: raw.size.unwrap_or_default(),
            comment: raw.comment.unwrap_or_default(),
        })
    }
}

/// Detailed image inspection metadata from `docker image inspect <id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInspectInfo {
    pub id: String,
    pub architecture: String,
    pub os: String,
    pub created: String,
    pub env: Vec<String>,
    pub entrypoint: Vec<String>,
    pub cmd: Vec<String>,
    pub exposed_ports: Vec<String>,
}

#[derive(Deserialize)]
struct RawInspectImage {
    #[serde(rename = "Id")]
    id: Option<String>,
    #[serde(rename = "ID")]
    capital_id: Option<String>,
    #[serde(rename = "Architecture")]
    architecture: Option<String>,
    #[serde(rename = "Os")]
    os: Option<String>,
    #[serde(rename = "Created")]
    created: Option<String>,
    #[serde(rename = "Config")]
    config: Option<RawImageConfig>,
}

#[derive(Deserialize)]
struct RawImageConfig {
    #[serde(rename = "Env")]
    env: Option<Vec<String>>,
    #[serde(rename = "Entrypoint")]
    entrypoint: Option<Vec<String>>,
    #[serde(rename = "Cmd")]
    cmd: Option<Vec<String>>,
    #[serde(rename = "ExposedPorts")]
    exposed_ports: Option<BTreeMap<String, serde_json::Value>>,
}

impl ImageInspectInfo {
    pub fn parse(json: &str) -> Result<Self, CommandError> {
        let trimmed = json.trim();
        if trimmed.is_empty() {
            return Err(CommandError::InvalidOutput {
                detail: "Empty image inspect output.".to_string(),
            });
        }

        let raw: RawInspectImage = if trimmed.starts_with('[') {
            let mut list: Vec<RawInspectImage> =
                serde_json::from_str(trimmed).map_err(|e| CommandError::InvalidOutput {
                    detail: e.to_string(),
                })?;
            if list.is_empty() {
                return Err(CommandError::InvalidOutput {
                    detail: "Image inspect array was empty.".to_string(),
                });
            }
            list.remove(0)
        } else {
            serde_json::from_str(trimmed).map_err(|e| CommandError::InvalidOutput {
                detail: e.to_string(),
            })?
        };

        let raw_id = raw
            .id
            .or(raw.capital_id)
            .unwrap_or_default()
            .trim()
            .to_string();
        if raw_id.is_empty() {
            return Err(CommandError::InvalidOutput {
                detail: "Image inspect output missing Id.".to_string(),
            });
        }

        let config = raw.config;
        let exposed_ports = config
            .as_ref()
            .and_then(|c| c.exposed_ports.as_ref())
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();

        Ok(Self {
            id: raw_id,
            architecture: raw.architecture.unwrap_or_default(),
            os: raw.os.unwrap_or_default(),
            created: raw.created.unwrap_or_default(),
            env: config.as_ref().and_then(|c| c.env.clone()).unwrap_or_default(),
            entrypoint: config
                .as_ref()
                .and_then(|c| c.entrypoint.clone())
                .unwrap_or_default(),
            cmd: config.and_then(|c| c.cmd).unwrap_or_default(),
            exposed_ports,
        })
    }
}

/// Disk usage summary row decoded from `docker system df --format '{{json .}}'`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDiskUsage {
    pub usage_type: String,
    pub total_count: String,
    pub active: String,
    pub size: String,
    pub reclaimable: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StringOrInt {
    Str(String),
    Int(i64),
}

impl StringOrInt {
    fn into_string(self) -> String {
        match self {
            Self::Str(s) => s,
            Self::Int(n) => n.to_string(),
        }
    }
}

#[derive(Deserialize)]
struct RawSystemDiskUsage {
    #[serde(rename = "Type")]
    usage_type: Option<String>,
    #[serde(rename = "TotalCount")]
    total_count: Option<StringOrInt>,
    #[serde(rename = "Active")]
    active: Option<StringOrInt>,
    #[serde(rename = "Size")]
    size: Option<String>,
    #[serde(rename = "Reclaimable")]
    reclaimable: Option<String>,
}

impl<'de> Deserialize<'de> for SystemDiskUsage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawSystemDiskUsage::deserialize(deserializer)?;
        let usage_type = raw.usage_type.unwrap_or_default().trim().to_string();
        if usage_type.is_empty() {
            return Err(serde::de::Error::custom(
                "SystemDiskUsage Type must not be empty.",
            ));
        }

        Ok(Self {
            usage_type,
            total_count: raw
                .total_count
                .map(StringOrInt::into_string)
                .unwrap_or_else(|| "0".to_string()),
            active: raw
                .active
                .map(StringOrInt::into_string)
                .unwrap_or_else(|| "0".to_string()),
            size: raw.size.unwrap_or_default(),
            reclaimable: raw.reclaimable.unwrap_or_default(),
        })
    }
}

/// Per-layer pull state parsed from `docker pull` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerProgress {
    pub layer_id: String,
    pub status: String,
    pub current_bytes: Option<i64>,
    pub total_bytes: Option<i64>,
    pub is_complete: bool,
}

impl LayerProgress {
    pub fn new(layer_id: impl Into<String>, status: impl Into<String>) -> Self {
        Self {
            layer_id: layer_id.into(),
            status: status.into(),
            current_bytes: None,
            total_bytes: None,
            is_complete: false,
        }
    }

    pub fn fraction(&self) -> f64 {
        if self.is_complete {
            return 1.0;
        }
        let lower = self.status.to_ascii_lowercase();
        if lower.starts_with("extracting") {
            if let (Some(current), Some(total)) = (self.current_bytes, self.total_bytes)
                && total > 0
            {
                let ratio = (current as f64 / total as f64).clamp(0.0, 1.0);
                return 0.85 + 0.14 * ratio;
            }
            return 0.85;
        }
        if lower.starts_with("download complete") {
            return 0.85;
        }
        if lower.starts_with("verifying checksum") {
            return 0.80;
        }
        if lower.starts_with("downloading") {
            if let (Some(current), Some(total)) = (self.current_bytes, self.total_bytes)
                && total > 0
            {
                let ratio = (current as f64 / total as f64).clamp(0.0, 1.0);
                return 0.80 * ratio;
            }
            return 0.05;
        }
        0.0
    }
}

static ANSI_ESCAPE_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1B\[[0-9;]*[A-Za-z]").expect("valid ANSI regex"));

/// Aggregated pull progress across all layers in a `docker pull` stream.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PullProgress {
    pub layers: HashMap<String, LayerProgress>,
    pub last_line: String,
}

impl PullProgress {
    pub fn overall_fraction(&self) -> Option<f64> {
        if self.layers.is_empty() {
            return None;
        }
        let sum: f64 = self.layers.values().map(LayerProgress::fraction).sum();
        Some((sum / self.layers.len() as f64).clamp(0.0, 1.0))
    }

    pub fn ingest(&mut self, raw_line: &str) {
        let stripped = ANSI_ESCAPE_PATTERN.replace_all(raw_line, "");
        let stripped = stripped.trim();
        if stripped.is_empty() {
            return;
        }
        self.last_line = stripped.to_string();

        let Some((candidate_id, detail)) = stripped.split_once(": ") else {
            return;
        };
        let candidate_id = candidate_id.trim();
        let detail = detail.trim();

        if !Self::is_layer_identifier(candidate_id, detail) {
            return;
        }

        let mut layer = self
            .layers
            .get(candidate_id)
            .cloned()
            .unwrap_or_else(|| LayerProgress::new(candidate_id, ""));

        if detail.starts_with("Downloading") {
            layer.status = "Downloading".to_string();
            layer.is_complete = false;
            if let Some((current, total)) = Self::parse_byte_ratio(detail) {
                layer.current_bytes = Some(current);
                layer.total_bytes = Some(total);
            }
        } else if detail.starts_with("Extracting") {
            layer.status = "Extracting".to_string();
            layer.is_complete = false;
            if let Some((current, total)) = Self::parse_byte_ratio(detail) {
                layer.current_bytes = Some(current);
                layer.total_bytes = Some(total);
            }
        } else if detail == "Pull complete" {
            layer.status = "Pull complete".to_string();
            layer.is_complete = true;
            if let Some(total) = layer.total_bytes {
                layer.current_bytes = Some(total);
            }
        } else if detail == "Already exists" {
            layer.status = "Already exists".to_string();
            layer.is_complete = true;
        } else if detail == "Download complete" {
            layer.status = "Download complete".to_string();
            if let Some(total) = layer.total_bytes {
                layer.current_bytes = Some(total);
            }
        } else if detail == "Verifying Checksum" {
            layer.status = "Verifying Checksum".to_string();
        } else if detail == "Pulling fs layer" || detail == "Waiting" {
            layer.status = detail.to_string();
            layer.is_complete = false;
        } else {
            return;
        }

        self.layers.insert(candidate_id.to_string(), layer);
    }

    fn is_layer_identifier(prefix: &str, detail: &str) -> bool {
        if prefix.is_empty() || prefix.chars().any(char::is_whitespace) {
            return false;
        }
        if matches!(prefix, "Digest" | "Status" | "Error" | "WARNING")
            || detail.starts_with("Pulling from")
        {
            return false;
        }
        true
    }

    fn parse_byte_ratio(detail: &str) -> Option<(i64, i64)> {
        let search_region = match detail.rfind(']') {
            Some(idx) => &detail[idx + 1..],
            None => detail,
        };
        let trimmed = search_region.trim();
        let (current_raw, rest) = trimmed.split_once('/')?;
        let current_part = current_raw.trim();
        let total_part = rest.split_whitespace().next().unwrap_or("");
        let current_bytes = ByteSizeParser::parse_bytes(current_part)?;
        let total_bytes = ByteSizeParser::parse_bytes(total_part)?;
        if total_bytes > 0 {
            Some((current_bytes, total_bytes))
        } else {
            None
        }
    }
}

static REPO_PATH_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:(?:[._]|__|[-]+)[a-z0-9]+)*$").expect("valid repo regex"));
static REGISTRY_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*(?::[0-9]+)?$").expect("valid registry regex"));
static TAG_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}$").expect("valid tag regex"));

/// Validates image references in `repo[:tag]` format for `docker tag`.
pub struct ImageTagValidator;

impl ImageTagValidator {
    pub fn is_valid(reference: &str) -> bool {
        if reference.is_empty() || reference.chars().any(char::is_whitespace) {
            return false;
        }

        let search_start = match reference.rfind('/') {
            Some(idx) => idx + 1,
            None => 0,
        };
        let suffix = &reference[search_start..];

        let (repo_part, tag_part) = match suffix.find(':') {
            Some(rel_colon) => {
                let abs_colon = search_start + rel_colon;
                let after_colon = &reference[abs_colon + 1..];
                if after_colon.contains(':') {
                    return false;
                }
                (&reference[..abs_colon], Some(after_colon))
            }
            None => (reference, None),
        };

        if !Self::is_valid_repository(repo_part) {
            return false;
        }

        match tag_part {
            Some(tag) => TAG_PATTERN.is_match(tag),
            None => true,
        }
    }

    fn is_valid_repository(repo: &str) -> bool {
        if repo.is_empty() {
            return false;
        }
        let components: Vec<&str> = repo.split('/').collect();
        if components.iter().any(|c| c.is_empty()) {
            return false;
        }

        let start_index = if components.len() > 1
            && (components[0] == "localhost"
                || components[0].contains('.')
                || components[0].contains(':'))
        {
            if !REGISTRY_PATTERN.is_match(components[0]) {
                return false;
            }
            1
        } else {
            0
        };

        if start_index >= components.len() {
            return false;
        }

        components[start_index..]
            .iter()
            .all(|component| REPO_PATH_PATTERN.is_match(component))
    }
}
