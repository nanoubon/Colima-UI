use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;

use crate::core::binary_locator::{BinaryKind, BinaryLocating, BinaryLocator};
use crate::core::command_runner::CommandStream;
use crate::core::error::CommandError;
use crate::models::container::{Container, ContainerInspectInfo, ContainerStats, RunContainerConfig};
use crate::models::image::{
    DockerImage, DockerVolume, ImageHistoryLayer, ImageInspectInfo, SystemDiskUsage,
};

/// Feature capabilities supported by a container runtime backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContainerEngineCapabilities {
    pub supports_system_df: bool,
    pub supports_volume_in_use: bool,
}

impl ContainerEngineCapabilities {
    pub const fn docker() -> Self {
        Self {
            supports_system_df: true,
            supports_volume_in_use: true,
        }
    }

    pub const fn nerdctl() -> Self {
        Self {
            supports_system_df: false,
            supports_volume_in_use: false,
        }
    }
}

/// Runtime backend abstraction for container and image operations.
#[async_trait]
pub trait ContainerEngine: Send + Sync {
    fn capabilities(&self) -> ContainerEngineCapabilities;
    fn context_label(&self) -> &str;

    async fn list_containers(&self) -> Result<Vec<Container>, CommandError>;
    async fn start_container(&self, id: &str) -> Result<(), CommandError>;
    async fn stop_container(&self, id: &str) -> Result<(), CommandError>;
    async fn restart_container(&self, id: &str) -> Result<(), CommandError>;
    async fn pause_container(&self, id: &str) -> Result<(), CommandError>;
    async fn unpause_container(&self, id: &str) -> Result<(), CommandError>;
    async fn kill_container(&self, id: &str) -> Result<(), CommandError>;
    async fn remove_container(&self, id: &str, force: bool) -> Result<(), CommandError>;
    fn stream_logs(&self, container_id: &str, tail: usize, timestamps: bool) -> CommandStream;
    async fn container_stats(&self) -> Result<Vec<ContainerStats>, CommandError>;
    async fn inspect_container(&self, id: &str) -> Result<ContainerInspectInfo, CommandError>;
    async fn prune_containers(&self) -> Result<String, CommandError>;
    fn exec_shell_applescript(&self, container_id: &str) -> String;

    async fn list_images(&self) -> Result<Vec<DockerImage>, CommandError>;
    fn pull_image(&self, reference: &str) -> CommandStream;
    async fn remove_image(&self, id: &str, force: bool) -> Result<(), CommandError>;
    async fn tag_image(&self, source: &str, target: &str) -> Result<(), CommandError>;
    async fn inspect_image(&self, id: &str) -> Result<ImageInspectInfo, CommandError>;
    async fn image_history(&self, id: &str) -> Result<Vec<ImageHistoryLayer>, CommandError>;
    async fn prune_images(&self, all_unused: bool) -> Result<String, CommandError>;
    async fn system_disk_usage(&self) -> Result<Vec<SystemDiskUsage>, CommandError>;

    async fn list_volumes(&self) -> Result<Vec<DockerVolume>, CommandError>;
    async fn remove_volume(&self, name: &str) -> Result<(), CommandError>;
    async fn prune_volumes(&self) -> Result<String, CommandError>;
    async fn run_container(&self, config: &RunContainerConfig) -> Result<String, CommandError>;
}

/// Shared CLI helper functions used by `CLIContainerEngine` and `ColimaService`.
pub struct ContainerEngineSupport;

impl ContainerEngineSupport {
    pub const DEFAULT_QUERY_TIMEOUT: Duration = Duration::from_secs(15);

    pub fn require_binary(
        kind: BinaryKind,
        locator: &dyn BinaryLocating,
    ) -> Result<PathBuf, CommandError> {
        if let Some(path) = locator.locate(kind) {
            return Ok(path);
        }
        Err(CommandError::BinaryNotFound {
            name: kind.as_str().to_string(),
            searched_paths: BinaryLocator::DEFAULT_SEARCH_DIRECTORIES
                .iter()
                .map(|dir| format!("{dir}/{}", kind.as_str()))
                .collect(),
        })
    }

    pub fn failed_stream(kind: BinaryKind) -> CommandStream {
        CommandStream::from_results(vec![Err(CommandError::BinaryNotFound {
            name: kind.as_str().to_string(),
            searched_paths: BinaryLocator::DEFAULT_SEARCH_DIRECTORIES
                .iter()
                .map(|dir| format!("{dir}/{}", kind.as_str()))
                .collect(),
        })])
    }

    pub fn shell_escape(value: &str) -> String {
        format!("'{}'", value.replace('\'', "'\\''"))
    }

    pub fn terminal_applescript(shell_command: &str) -> String {
        let escaped = shell_command
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        format!(
            "tell application \"Terminal\"\n    activate\n    do script \"{escaped}\"\nend tell"
        )
    }
}
