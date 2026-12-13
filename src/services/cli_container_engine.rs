use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;

use crate::core::binary_locator::{BinaryKind, BinaryLocating};
use crate::core::command_runner::{CommandRunner, CommandStream};
use crate::core::error::CommandError;
use crate::models::container::{Container, ContainerInspectInfo, ContainerStats, RunContainerConfig};
use crate::models::image::{
    DockerImage, DockerVolume, ImageHistoryLayer, ImageInspectInfo, SystemDiskUsage,
};
use crate::models::json_lines::decode_json_lines;
use crate::services::container_engine::{
    ContainerEngine, ContainerEngineCapabilities, ContainerEngineSupport,
};

/// Executes container and image commands through a container CLI:
/// `docker --context <name>` (docker runtime) or `colima nerdctl -p <profile> --` (containerd runtime).
pub struct CLIContainerEngine {
    capabilities: ContainerEngineCapabilities,
    context_label: String,
    binary: BinaryKind,
    argument_prefix: Vec<String>,
    shell_argument_prefix: String,
    runner: Arc<dyn CommandRunner>,
    locator: Arc<dyn BinaryLocating>,
}

impl CLIContainerEngine {
    pub fn docker(
        context_name: impl Into<String>,
        runner: Arc<dyn CommandRunner>,
        locator: Arc<dyn BinaryLocating>,
    ) -> Self {
        let context_name = context_name.into();
        Self {
            capabilities: ContainerEngineCapabilities::docker(),
            binary: BinaryKind::Docker,
            argument_prefix: vec!["--context".to_string(), context_name.clone()],
            shell_argument_prefix: format!(
                "--context {}",
                ContainerEngineSupport::shell_escape(&context_name)
            ),
            context_label: context_name,
            runner,
            locator,
        }
    }

    pub fn nerdctl(
        profile_name: impl Into<String>,
        runner: Arc<dyn CommandRunner>,
        locator: Arc<dyn BinaryLocating>,
    ) -> Self {
        let profile_name = profile_name.into();
        Self {
            capabilities: ContainerEngineCapabilities::nerdctl(),
            binary: BinaryKind::Colima,
            argument_prefix: vec![
                "nerdctl".to_string(),
                "-p".to_string(),
                profile_name.clone(),
                "--".to_string(),
            ],
            shell_argument_prefix: format!(
                "nerdctl -p {} --",
                ContainerEngineSupport::shell_escape(&profile_name)
            ),
            context_label: profile_name,
            runner,
            locator,
        }
    }

    fn prefixed_arguments(&self, arguments: Vec<String>) -> Vec<String> {
        let mut out = Vec::with_capacity(self.argument_prefix.len() + arguments.len());
        out.extend(self.argument_prefix.iter().cloned());
        out.extend(arguments);
        out
    }

    async fn run_query(&self, arguments: Vec<String>) -> Result<String, CommandError> {
        let exe = ContainerEngineSupport::require_binary(self.binary, self.locator.as_ref())?;
        self.runner
            .run(
                &exe,
                &self.prefixed_arguments(arguments),
                Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT),
            )
            .await
    }

    async fn run_mutation(&self, arguments: Vec<String>) -> Result<String, CommandError> {
        let exe = ContainerEngineSupport::require_binary(self.binary, self.locator.as_ref())?;
        self.runner
            .run(&exe, &self.prefixed_arguments(arguments), None)
            .await
    }

    fn stream_command(&self, arguments: Vec<String>) -> CommandStream {
        let Some(exe) = self.locator.locate(self.binary) else {
            return ContainerEngineSupport::failed_stream(self.binary);
        };
        self.runner.stream(&exe, &self.prefixed_arguments(arguments))
    }
}

#[async_trait]
impl ContainerEngine for CLIContainerEngine {
    fn capabilities(&self) -> ContainerEngineCapabilities {
        self.capabilities
    }

    fn context_label(&self) -> &str {
        &self.context_label
    }

    async fn list_containers(&self) -> Result<Vec<Container>, CommandError> {
        let output = self
            .run_query(vec![
                "ps".to_string(),
                "-a".to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn start_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["start".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn stop_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["stop".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn restart_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["restart".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn pause_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["pause".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn unpause_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["unpause".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn kill_container(&self, id: &str) -> Result<(), CommandError> {
        self.run_mutation(vec!["kill".to_string(), id.to_string()])
            .await?;
        Ok(())
    }

    async fn remove_container(&self, id: &str, force: bool) -> Result<(), CommandError> {
        let args = if force {
            vec!["rm".to_string(), "-f".to_string(), id.to_string()]
        } else {
            vec!["rm".to_string(), id.to_string()]
        };
        self.run_mutation(args).await?;
        Ok(())
    }

    fn stream_logs(&self, container_id: &str, tail: usize, timestamps: bool) -> CommandStream {
        let mut args = vec![
            "logs".to_string(),
            "-f".to_string(),
            "--tail".to_string(),
            tail.to_string(),
        ];
        if timestamps {
            args.push("--timestamps".to_string());
        }
        args.push(container_id.to_string());
        self.stream_command(args)
    }

    async fn container_stats(&self) -> Result<Vec<ContainerStats>, CommandError> {
        let output = self
            .run_query(vec![
                "stats".to_string(),
                "--no-stream".to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn inspect_container(&self, id: &str) -> Result<ContainerInspectInfo, CommandError> {
        let output = self
            .run_query(vec!["inspect".to_string(), id.to_string()])
            .await?;
        ContainerInspectInfo::parse(&output)
    }

    async fn prune_containers(&self) -> Result<String, CommandError> {
        let output = self
            .run_mutation(vec![
                "container".to_string(),
                "prune".to_string(),
                "-f".to_string(),
            ])
            .await?;
        Ok(output.trim().to_string())
    }

    fn exec_shell_applescript(&self, container_id: &str) -> String {
        let escaped_id = ContainerEngineSupport::shell_escape(container_id);
        let exe_path = self
            .locator
            .locate(self.binary)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.binary.as_str().to_string());
        let exe = ContainerEngineSupport::shell_escape(&exe_path);
        let shell_command = format!(
            "{exe} {} exec -it {escaped_id} sh -c 'command -v bash >/dev/null 2>&1 && exec bash || exec sh'",
            self.shell_argument_prefix
        );
        ContainerEngineSupport::terminal_applescript(&shell_command)
    }

    async fn list_images(&self) -> Result<Vec<DockerImage>, CommandError> {
        let output = self
            .run_query(vec![
                "images".to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        Ok(decode_json_lines(&output))
    }

    fn pull_image(&self, reference: &str) -> CommandStream {
        self.stream_command(vec!["pull".to_string(), reference.to_string()])
    }

    async fn remove_image(&self, id: &str, force: bool) -> Result<(), CommandError> {
        let args = if force {
            vec!["rmi".to_string(), "-f".to_string(), id.to_string()]
        } else {
            vec!["rmi".to_string(), id.to_string()]
        };
        self.run_mutation(args).await?;
        Ok(())
    }

    async fn tag_image(&self, source: &str, target: &str) -> Result<(), CommandError> {
        self.run_mutation(vec![
            "tag".to_string(),
            source.to_string(),
            target.to_string(),
        ])
        .await?;
        Ok(())
    }

    async fn inspect_image(&self, id: &str) -> Result<ImageInspectInfo, CommandError> {
        let output = self
            .run_query(vec![
                "image".to_string(),
                "inspect".to_string(),
                id.to_string(),
            ])
            .await?;
        ImageInspectInfo::parse(&output)
    }

    async fn image_history(&self, id: &str) -> Result<Vec<ImageHistoryLayer>, CommandError> {
        let output = self
            .run_query(vec![
                "history".to_string(),
                id.to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn prune_images(&self, all_unused: bool) -> Result<String, CommandError> {
        let args = if all_unused {
            vec![
                "image".to_string(),
                "prune".to_string(),
                "-a".to_string(),
                "-f".to_string(),
            ]
        } else {
            vec!["image".to_string(), "prune".to_string(), "-f".to_string()]
        };
        let output = self.run_mutation(args).await?;
        Ok(output.trim().to_string())
    }

    async fn system_disk_usage(&self) -> Result<Vec<SystemDiskUsage>, CommandError> {
        if !self.capabilities.supports_system_df {
            return Ok(Vec::new());
        }
        let output = self
            .run_query(vec![
                "system".to_string(),
                "df".to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        Ok(decode_json_lines(&output))
    }

    async fn list_volumes(&self) -> Result<Vec<DockerVolume>, CommandError> {
        let output = self
            .run_query(vec![
                "volume".to_string(),
                "ls".to_string(),
                "--format".to_string(),
                "{{json .}}".to_string(),
            ])
            .await?;
        let mut volumes: Vec<DockerVolume> = decode_json_lines(&output);
        if !self.capabilities.supports_volume_in_use {
            return Ok(volumes);
        }

        let used_output = self
            .run_query(vec![
                "volume".to_string(),
                "ls".to_string(),
                "-q".to_string(),
                "--filter".to_string(),
                "dangling=false".to_string(),
            ])
            .await?;
        let used_names: HashSet<&str> = used_output.lines().map(str::trim).collect();
        for vol in &mut volumes {
            vol.in_use = used_names.contains(vol.name.as_str());
        }
        Ok(volumes)
    }

    async fn remove_volume(&self, name: &str) -> Result<(), CommandError> {
        self.run_mutation(vec![
            "volume".to_string(),
            "rm".to_string(),
            name.to_string(),
        ])
        .await?;
        Ok(())
    }

    async fn prune_volumes(&self) -> Result<String, CommandError> {
        let output = self
            .run_mutation(vec![
                "volume".to_string(),
                "prune".to_string(),
                "-a".to_string(),
                "-f".to_string(),
            ])
            .await?;
        Ok(output.trim().to_string())
    }

    async fn run_container(&self, config: &RunContainerConfig) -> Result<String, CommandError> {
        let output = self.run_mutation(config.build_run_arguments()).await?;
        Ok(output.trim().to_string())
    }
}
