mod common;

use std::path::Path;

use colima_ui::core::command_runner::CommandStream;
use colima_ui::core::error::CommandError;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::DockerVolume;
use colima_ui::services::cli_container_engine::CLIContainerEngine;
use colima_ui::services::container_engine::{ContainerEngine, ContainerEngineCapabilities};
use common::{MockBinaryLocator, MockRunner, load_fixture};

#[tokio::test]
async fn capabilities_disable_system_df_and_context_label_reflects_profile() {
    let runner = MockRunner::new();
    let engine = CLIContainerEngine::nerdctl(
        "containerd-dev",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    assert_eq!(engine.capabilities(), ContainerEngineCapabilities::nerdctl());
    assert!(!engine.capabilities().supports_system_df);
    assert_eq!(engine.context_label(), "containerd-dev");

    let df = engine.system_disk_usage().await.expect("df");
    assert!(df.is_empty());
    assert!(runner.invocations().is_empty());
}

#[tokio::test]
async fn volume_list_skips_in_use_query_on_nerdctl() {
    let runner = MockRunner::new();
    runner.set_run_handler(|_| Ok(r#"{"Driver":"local","Name":"pgdata"}"#.to_string() + "\n"));
    let engine = CLIContainerEngine::nerdctl(
        "work",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    let volumes = engine.list_volumes().await.expect("list volumes");
    assert_eq!(volumes, vec![DockerVolume::new("pgdata", "local", false)]);
    assert_eq!(runner.invocations().len(), 1);
}

#[tokio::test]
async fn runs_container_and_image_commands_through_colima_nerdctl() {
    let ps_raw = load_fixture("docker-ps.jsonl");
    let images_raw = load_fixture("docker-images.jsonl");

    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if inv.arguments.iter().any(|a| a == "ps") {
            return Ok(ps_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "images") {
            return Ok(images_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "run") {
            return Ok("nerdctl_cid\n".to_string());
        }
        Ok(String::new())
    });
    runner.set_stream_handler(|_, args| CommandStream::from_results(vec![Ok(args.join(" "))]));

    let engine = CLIContainerEngine::nerdctl(
        "work",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    let containers = engine.list_containers().await.expect("ps");
    engine.start_container("c1").await.expect("start");
    engine.stop_container("c1").await.expect("stop");
    let images = engine.list_images().await.expect("images");
    let run_id = engine
        .run_container(&RunContainerConfig {
            image: "alpine:latest".to_string(),
            ..Default::default()
        })
        .await
        .expect("run");

    let mut logs = Vec::new();
    let mut log_stream = engine.stream_logs("c1", 100, false);
    while let Some(item) = log_stream.next().await {
        logs.push(item.expect("log line"));
    }

    let mut pull_output = Vec::new();
    let mut pull_stream = engine.pull_image("alpine:latest");
    while let Some(item) = pull_stream.next().await {
        pull_output.push(item.expect("pull line"));
    }

    assert_eq!(containers.len(), 4);
    assert_eq!(images.len(), 3);
    assert_eq!(run_id, "nerdctl_cid");
    assert_eq!(logs, vec!["nerdctl -p work -- logs -f --tail 100 c1"]);
    assert_eq!(pull_output, vec!["nerdctl -p work -- pull alpine:latest"]);

    let invs = runner.invocations();
    assert!(
        invs.iter()
            .all(|i| i.executable == Path::new("/opt/homebrew/bin/colima"))
    );
    let args: Vec<Vec<String>> = invs.into_iter().map(|i| i.arguments).collect();
    assert_eq!(
        args,
        vec![
            vec!["nerdctl", "-p", "work", "--", "ps", "-a", "--format", "{{json .}}"],
            vec!["nerdctl", "-p", "work", "--", "start", "c1"],
            vec!["nerdctl", "-p", "work", "--", "stop", "c1"],
            vec!["nerdctl", "-p", "work", "--", "images", "--format", "{{json .}}"],
            vec!["nerdctl", "-p", "work", "--", "run", "-d", "alpine:latest"],
            vec!["nerdctl", "-p", "work", "--", "logs", "-f", "--tail", "100", "c1"],
            vec!["nerdctl", "-p", "work", "--", "pull", "alpine:latest"],
        ]
    );
}

#[test]
fn exec_shell_applescript_escapes_profile_name_and_container_id() {
    let engine = CLIContainerEngine::nerdctl(
        "dev'profile",
        MockRunner::new(),
        MockBinaryLocator::default_live(),
    );
    let script = engine.exec_shell_applescript(r#"ctr"1"#);

    assert!(script.contains(r#"tell application "Terminal""#));
    assert!(script.contains("'/opt/homebrew/bin/colima' nerdctl -p"));
    assert!(script.contains("exec -it"));
    assert!(script.contains("bash"));
    assert!(script.contains("exec sh"));
    assert!(script.contains(r#"dev'\\''profile"#));
    assert!(script.contains(r#"ctr\"1"#));
}

#[tokio::test]
async fn throws_binary_not_found_when_colima_missing() {
    let locator = MockBinaryLocator::with_paths(None, Some("/opt/homebrew/bin/docker"));
    let engine = CLIContainerEngine::nerdctl("work", MockRunner::new(), locator);

    assert!(matches!(
        engine.list_containers().await,
        Err(CommandError::BinaryNotFound { ref name, .. }) if name == "colima"
    ));
}
