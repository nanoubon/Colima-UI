use serde::{Deserialize, Deserializer};

use crate::core::format::format_bytes_binary;

/// Lifecycle state reported by `colima list --json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ProfileStatus {
    Running,
    Stopped,
    Broken,
    #[default]
    Unknown,
}

impl ProfileStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Stopped => "Stopped",
            Self::Broken => "Broken",
            Self::Unknown => "Unknown",
        }
    }
}

impl<'de> Deserialize<'de> for ProfileStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Option::<String>::deserialize(deserializer)?.unwrap_or_default();
        Ok(match raw.trim().to_ascii_lowercase().as_str() {
            "running" => Self::Running,
            "stopped" => Self::Stopped,
            "broken" => Self::Broken,
            _ => Self::Unknown,
        })
    }
}

/// Represents a Colima VM profile returned by `colima list --json`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ColimaProfile {
    pub name: String,
    pub status: ProfileStatus,
    pub arch: Option<String>,
    pub cpus: Option<i32>,
    pub memory: Option<i64>,
    pub disk: Option<i64>,
    pub runtime: Option<String>,
    pub address: Option<String>,
    pub kubernetes: Option<bool>,
}

impl ColimaProfile {
    pub fn new(name: impl Into<String>, status: ProfileStatus) -> Self {
        Self {
            name: name.into(),
            status,
            arch: None,
            cpus: None,
            memory: None,
            disk: None,
            runtime: None,
            address: None,
            kubernetes: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.status == ProfileStatus::Running
    }

    /// Docker context name used by Colima (`colima` for default, `colima-<profile>` otherwise).
    pub fn docker_context_name(&self) -> String {
        if self.name == "default" {
            "colima".to_string()
        } else {
            format!("colima-{}", self.name)
        }
    }

    pub fn formatted_memory(&self) -> Option<String> {
        self.memory.map(format_bytes_binary)
    }

    pub fn formatted_disk(&self) -> Option<String> {
        self.disk.map(format_bytes_binary)
    }
}

#[derive(Deserialize)]
struct RawColimaProfile {
    name: Option<String>,
    status: Option<ProfileStatus>,
    arch: Option<String>,
    cpus: Option<i32>,
    cpu: Option<i32>,
    memory: Option<i64>,
    disk: Option<i64>,
    runtime: Option<String>,
    address: Option<String>,
    kubernetes: Option<bool>,
}

impl<'de> Deserialize<'de> for ColimaProfile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawColimaProfile::deserialize(deserializer)?;
        let name = raw
            .name
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            return Err(serde::de::Error::custom(
                "ColimaProfile name must not be empty.",
            ));
        }

        Ok(Self {
            name,
            status: raw.status.unwrap_or(ProfileStatus::Unknown),
            arch: raw.arch,
            cpus: raw.cpus.or(raw.cpu),
            memory: raw.memory,
            disk: raw.disk,
            runtime: raw.runtime,
            address: raw.address,
            kubernetes: raw.kubernetes,
        })
    }
}

/// Detailed runtime status returned by `colima status -p <profile> --json`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ColimaStatus {
    pub display_name: Option<String>,
    pub driver: Option<String>,
    pub arch: Option<String>,
    pub runtime: Option<String>,
    pub mount_type: Option<String>,
    pub docker_socket: Option<String>,
    pub containerd_socket: Option<String>,
    pub kubernetes: Option<bool>,
    pub cpu: Option<i32>,
    pub memory: Option<i64>,
    pub disk: Option<i64>,
    pub address: Option<String>,
}

#[derive(Deserialize)]
struct RawColimaStatus {
    display_name: Option<String>,
    driver: Option<String>,
    arch: Option<String>,
    runtime: Option<String>,
    mount_type: Option<String>,
    docker_socket: Option<String>,
    containerd_socket: Option<String>,
    kubernetes: Option<bool>,
    cpu: Option<i32>,
    cpus: Option<i32>,
    memory: Option<i64>,
    disk: Option<i64>,
    address: Option<String>,
    ip_address: Option<String>,
}

impl<'de> Deserialize<'de> for ColimaStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawColimaStatus::deserialize(deserializer)?;
        Ok(Self {
            display_name: raw.display_name,
            driver: raw.driver,
            arch: raw.arch,
            runtime: raw.runtime,
            mount_type: raw.mount_type,
            docker_socket: raw.docker_socket,
            containerd_socket: raw.containerd_socket,
            kubernetes: raw.kubernetes,
            cpu: raw.cpu.or(raw.cpus),
            memory: raw.memory,
            disk: raw.disk,
            address: raw.address.or(raw.ip_address),
        })
    }
}

/// Represents an entry returned by `docker context ls --format json`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DockerContext {
    pub name: String,
    pub description: Option<String>,
    pub docker_endpoint: Option<String>,
    pub current: bool,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct RawDockerContext {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "Description")]
    description: Option<String>,
    #[serde(rename = "DockerEndpoint")]
    docker_endpoint: Option<String>,
    #[serde(rename = "Current")]
    current: Option<bool>,
    #[serde(rename = "Error")]
    error: Option<String>,
}

impl<'de> Deserialize<'de> for DockerContext {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawDockerContext::deserialize(deserializer)?;
        let name = raw
            .name
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            return Err(serde::de::Error::custom(
                "DockerContext Name must not be empty.",
            ));
        }

        Ok(Self {
            name,
            description: raw.description,
            docker_endpoint: raw.docker_endpoint,
            current: raw.current.unwrap_or(false),
            error: raw.error,
        })
    }
}
