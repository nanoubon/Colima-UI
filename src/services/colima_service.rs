use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;

use crate::core::binary_locator::{BinaryKind, BinaryLocating};
use crate::core::command_runner::{CommandRunner, CommandStream};
use crate::core::error::CommandError;
use crate::models::json_lines::decode_json_lines;
use crate::models::profile::{ColimaProfile, ColimaStatus, DockerContext};
use crate::models::profile_create::ProfileCreateConfig;
use crate::services::container_engine::ContainerEngineSupport;

/// Protocol for Colima and Docker context operations consumed by `ProfileStore`.
#[async_trait]
pub trait ColimaServicing: Send + Sync {
    async fn list_profiles(&self) -> Result<Vec<ColimaProfile>, CommandError>;
    async fn status(&self, profile: &str) -> Result<ColimaStatus, CommandError>;
    fn start(&self, profile: &str) -> CommandStream;
    fn create_and_start(&self, config: &ProfileCreateConfig) -> CommandStream;
    async fn stop(&self, profile: &str) -> Result<(), CommandError>;
    fn restart(&self, profile: &str) -> CommandStream;
    async fn delete(&self, profile: &str) -> Result<(), CommandError>;
    async fn list_docker_contexts(&self) -> Result<Vec<DockerContext>, CommandError>;
    async fn use_docker_context(&self, name: &str) -> Result<(), CommandError>;
    fn config_file_path(&self, profile: &str) -> PathBuf;
    async fn read_config(&self, profile: &str) -> Result<String, String>;
    async fn write_config(&self, contents: &str, profile: &str) -> Result<(), String>;
}

/// Executes `colima` and `docker context` CLI commands through `CommandRunner`.
pub struct ColimaService {
    runner: Arc<dyn CommandRunner>,
    locator: Arc<dyn BinaryLocating>,
    home_directory: PathBuf,
}

impl ColimaService {
    pub fn new(
        runner: Arc<dyn CommandRunner>,
        locator: Arc<dyn BinaryLocating>,
        home_directory: PathBuf,
    ) -> Self {
        Self {
            runner,
            locator,
            home_directory,
        }
    }

    pub fn live(runner: Arc<dyn CommandRunner>, locator: Arc<dyn BinaryLocating>) -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        Self::new(runner, locator, home)
    }

    pub fn docker_context_name(profile: &str) -> String {
        if profile == "default" {
            "colima".to_string()
        } else {
            format!("colima-{profile}")
        }
    }

    /// Generates an AppleScript that opens Terminal.app and runs `colima ssh -p <profile>`.
    pub fn shell_applescript(profile: &str, colima_path: &str) -> String {
        let shell_command = format!(
            "{} ssh -p {}",
            ContainerEngineSupport::shell_escape(colima_path),
            ContainerEngineSupport::shell_escape(profile)
        );
        ContainerEngineSupport::terminal_applescript(&shell_command)
    }

    fn stream_colima(&self, arguments: Vec<String>) -> CommandStream {
        let Some(exe) = self.locator.locate(BinaryKind::Colima) else {
            return ContainerEngineSupport::failed_stream(BinaryKind::Colima);
        };
        self.runner.stream(&exe, &arguments)
    }
}

#[async_trait]
impl ColimaServicing for ColimaService {
    async fn list_profiles(&self) -> Result<Vec<ColimaProfile>, CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Colima, self.locator.as_ref())?;
        let output = self
            .runner
            .run(
                &exe,
                &["list".to_string(), "--json".to_string()],
                Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT),
            )
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn status(&self, profile: &str) -> Result<ColimaStatus, CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Colima, self.locator.as_ref())?;
        let output = self
            .runner
            .run(
                &exe,
                &[
                    "status".to_string(),
                    "-p".to_string(),
                    profile.to_string(),
                    "--json".to_string(),
                ],
                Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT),
            )
            .await?;
        let trimmed = output.trim();
        if trimmed.is_empty() {
            return Err(CommandError::InvalidOutput {
                detail: format!("Empty status response for profile '{profile}'."),
            });
        }
        serde_json::from_str::<ColimaStatus>(trimmed).map_err(|e| CommandError::InvalidOutput {
            detail: e.to_string(),
        })
    }

    fn start(&self, profile: &str) -> CommandStream {
        self.stream_colima(vec!["start".to_string(), profile.to_string()])
    }

    fn create_and_start(&self, config: &ProfileCreateConfig) -> CommandStream {
        self.stream_colima(config.build_arguments())
    }

    async fn stop(&self, profile: &str) -> Result<(), CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Colima, self.locator.as_ref())?;
        self.runner
            .run(&exe, &["stop".to_string(), profile.to_string()], None)
            .await?;
        Ok(())
    }

    fn restart(&self, profile: &str) -> CommandStream {
        self.stream_colima(vec!["restart".to_string(), profile.to_string()])
    }

    async fn delete(&self, profile: &str) -> Result<(), CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Colima, self.locator.as_ref())?;
        self.runner
            .run(
                &exe,
                &[
                    "delete".to_string(),
                    profile.to_string(),
                    "--force".to_string(),
                ],
                None,
            )
            .await?;
        Ok(())
    }

    async fn list_docker_contexts(&self) -> Result<Vec<DockerContext>, CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Docker, self.locator.as_ref())?;
        let output = self
            .runner
            .run(
                &exe,
                &[
                    "context".to_string(),
                    "ls".to_string(),
                    "--format".to_string(),
                    "json".to_string(),
                ],
                Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT),
            )
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn use_docker_context(&self, name: &str) -> Result<(), CommandError> {
        let exe = ContainerEngineSupport::require_binary(BinaryKind::Docker, self.locator.as_ref())?;
        self.runner
            .run(
                &exe,
                &["context".to_string(), "use".to_string(), name.to_string()],
                Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT),
            )
            .await?;
        Ok(())
    }

    fn config_file_path(&self, profile: &str) -> PathBuf {
        self.home_directory
            .join(".colima")
            .join(profile)
            .join("colima.yaml")
    }

    async fn read_config(&self, profile: &str) -> Result<String, String> {
        let path = self.config_file_path(profile);
        tokio::task::spawn_blocking(move || std::fs::read_to_string(&path))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())
    }

    async fn write_config(&self, contents: &str, profile: &str) -> Result<(), String> {
        let path = self.config_file_path(profile);
        let contents = contents.to_string();
        tokio::task::spawn_blocking(move || {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let temp_path = path.with_extension("yaml.tmp");
            std::fs::write(&temp_path, contents).map_err(|e| e.to_string())?;
            std::fs::rename(&temp_path, &path).map_err(|e| e.to_string())?;
            Ok(())
        })
        .await
        .map_err(|e| e.to_string())?
    }
}
