mod common;

use std::path::PathBuf;

use colima_ui::core::command_runner::CommandStream;
use colima_ui::core::error::CommandError;
use colima_ui::services::colima_service::{ColimaService, ColimaServicing};
use colima_ui::services::container_engine::ContainerEngineSupport;
use common::{MockBinaryLocator, MockRunner};
use tempfile::tempdir;

#[tokio::test]
async fn list_profiles_sends_exact_cli_args_and_timeout() {
    let runner = MockRunner::new();
    runner.set_run_handler(|_| {
        Ok(r#"{"name":"default","status":"Running","arch":"aarch64","cpus":2,"memory":2147483648,"disk":107374182400,"runtime":"docker"}"#.to_string())
    });
    let service = ColimaService::new(
        runner.clone(),
        MockBinaryLocator::default_live(),
        PathBuf::from("/tmp"),
    );

    let profiles = service.list_profiles().await.expect("list profiles");
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].name, "default");

    let invs = runner.invocations();
    assert_eq!(invs.len(), 1);
    assert_eq!(invs[0].executable, PathBuf::from("/opt/homebrew/bin/colima"));
    assert_eq!(invs[0].arguments, vec!["list", "--json"]);
    assert_eq!(invs[0].timeout, Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT));
}

#[tokio::test]
async fn status_stop_and_delete_forward_expected_arguments() {
    let runner = MockRunner::new();
    runner.set_run_handler(|inv| {
        if inv.arguments.first().map(String::as_str) == Some("status") {
            Ok(r#"{"display_name":"work","driver":"vz","runtime":"containerd","cpu":4}"#.to_string())
        } else {
            Ok(String::new())
        }
    });
    let service = ColimaService::new(
        runner.clone(),
        MockBinaryLocator::default_live(),
        PathBuf::from("/tmp"),
    );

    let status = service.status("work").await.expect("status");
    service.stop("work").await.expect("stop");
    service.delete("work").await.expect("delete");

    assert_eq!(status.display_name.as_deref(), Some("work"));
    assert_eq!(status.cpu, Some(4));

    let args: Vec<Vec<String>> = runner.invocations().into_iter().map(|i| i.arguments).collect();
    assert_eq!(
        args,
        vec![
            vec!["status", "-p", "work", "--json"],
            vec!["stop", "work"],
            vec!["delete", "work", "--force"],
        ]
    );
}

#[tokio::test]
async fn start_and_restart_stream_output_lines() {
    let runner = MockRunner::new();
    runner.set_stream_handler(|_, args| {
        let last = args.last().cloned().unwrap_or_default();
        CommandStream::from_results(vec![
            Ok(format!("INFO starting {last}")),
            Ok("INFO done".to_string()),
        ])
    });
    let service = ColimaService::new(
        runner.clone(),
        MockBinaryLocator::default_live(),
        PathBuf::from("/tmp"),
    );

    let mut lines = Vec::new();
    let mut start_stream = service.start("dev");
    while let Some(item) = start_stream.next().await {
        lines.push(item.expect("start line"));
    }
    let mut restart_stream = service.restart("dev");
    while let Some(item) = restart_stream.next().await {
        lines.push(item.expect("restart line"));
    }

    assert_eq!(lines.len(), 4);
    let args: Vec<Vec<String>> = runner.invocations().into_iter().map(|i| i.arguments).collect();
    assert_eq!(args, vec![vec!["start", "dev"], vec!["restart", "dev"]]);
}

#[tokio::test]
async fn throws_binary_not_found_when_colima_missing() {
    let service = ColimaService::new(
        MockRunner::new(),
        MockBinaryLocator::with_paths(None, None),
        PathBuf::from("/tmp"),
    );

    assert!(matches!(
        service.list_profiles().await,
        Err(CommandError::BinaryNotFound { ref name, .. }) if name == "colima"
    ));

    let mut stream = service.start("default");
    let first = stream.next().await.expect("error item");
    assert!(matches!(
        first,
        Err(CommandError::BinaryNotFound { ref name, .. }) if name == "colima"
    ));
}

#[tokio::test]
async fn docker_context_list_and_switch_call_docker_binary() {
    let runner = MockRunner::new();
    runner.set_run_handler(|inv| {
        if inv.arguments == vec!["context", "ls", "--format", "json"] {
            Ok(r#"{"Current":true,"Name":"colima","DockerEndpoint":"unix:///tmp/docker.sock"}"#.to_string())
        } else {
            Ok(String::new())
        }
    });
    let service = ColimaService::new(
        runner.clone(),
        MockBinaryLocator::default_live(),
        PathBuf::from("/tmp"),
    );

    let contexts = service.list_docker_contexts().await.expect("contexts");
    service.use_docker_context("colima-work").await.expect("use context");

    assert_eq!(contexts.len(), 1);
    assert_eq!(contexts[0].name, "colima");
    let invs = runner.invocations();
    assert_eq!(invs[0].executable, PathBuf::from("/opt/homebrew/bin/docker"));
    assert_eq!(invs[1].arguments, vec!["context", "use", "colima-work"]);
}

#[tokio::test]
async fn reads_and_writes_colima_yaml_inside_profile_directory() {
    let dir = tempdir().expect("tempdir");
    let service = ColimaService::new(
        MockRunner::new(),
        MockBinaryLocator::default_live(),
        dir.path().to_path_buf(),
    );
    let yaml = "cpu: 4\nmemory: 8\n";

    service.write_config(yaml, "staging").await.expect("write config");
    let loaded = service.read_config("staging").await.expect("read config");

    assert_eq!(loaded, yaml);
    assert_eq!(
        service.config_file_path("staging"),
        dir.path().join(".colima/staging/colima.yaml")
    );
}

#[test]
fn applescript_generation_safely_escapes_quotes_and_backslashes() {
    let script = ColimaService::shell_applescript(r#"foo"bar'baz\qux"#, "colima");
    assert!(script.contains(r#"tell application "Terminal""#));
    assert!(script.contains(r#"'colima' ssh -p 'foo\"bar'\\''baz\\qux'"#));

    let custom = ColimaService::shell_applescript("dev", "/opt/my tools/colima");
    assert!(custom.contains("'/opt/my tools/colima' ssh -p 'dev'"));
}
