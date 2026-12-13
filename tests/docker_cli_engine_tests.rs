mod common;

use std::path::Path;

use colima_ui::core::command_runner::CommandStream;
use colima_ui::core::error::CommandError;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::DockerVolume;
use colima_ui::services::cli_container_engine::CLIContainerEngine;
use colima_ui::services::container_engine::{
    ContainerEngine, ContainerEngineCapabilities, ContainerEngineSupport,
};
use common::{MockBinaryLocator, MockRunner, load_fixture};

#[test]
fn capabilities_and_context_label_reflect_docker_context() {
    let engine = CLIContainerEngine::docker(
        "colima-work",
        MockRunner::new(),
        MockBinaryLocator::default_live(),
    );
    assert_eq!(engine.capabilities(), ContainerEngineCapabilities::docker());
    assert_eq!(engine.context_label(), "colima-work");
}

#[tokio::test]
async fn volume_commands_parse_json_lines_and_prefix_context() {
    let runner = MockRunner::new();
    runner.set_run_handler(|inv| {
        if !inv.arguments.iter().any(|a| a == "ls") {
            return Ok(String::new());
        }
        if inv.arguments.iter().any(|a| a == "dangling=false") {
            return Ok("pgdata\n".to_string());
        }
        Ok(r#"{"Availability":"N/A","Driver":"local","Labels":"","Mountpoint":"/var/lib/docker/volumes/pgdata/_data","Name":"pgdata","Scope":"local","Size":"N/A"}
{"Driver":"local","Name":"cache"}"#
            .to_string())
    });

    let engine = CLIContainerEngine::docker(
        "colima-dev",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    let volumes = engine.list_volumes().await.expect("list volumes");
    engine.remove_volume("pgdata").await.expect("remove volume");
    engine.prune_volumes().await.expect("prune volumes");

    assert_eq!(
        volumes,
        vec![
            DockerVolume::new("pgdata", "local", true),
            DockerVolume::new("cache", "local", false),
        ]
    );

    let args: Vec<Vec<String>> = runner.invocations().into_iter().map(|i| i.arguments).collect();
    assert_eq!(
        args,
        vec![
            vec!["--context", "colima-dev", "volume", "ls", "--format", "{{json .}}"],
            vec!["--context", "colima-dev", "volume", "ls", "-q", "--filter", "dangling=false"],
            vec!["--context", "colima-dev", "volume", "rm", "pgdata"],
            vec!["--context", "colima-dev", "volume", "prune", "-a", "-f"],
        ]
    );
}

#[tokio::test]
async fn all_container_query_and_lifecycle_commands_prefix_context() {
    let ps_raw = load_fixture("docker-ps.jsonl");
    let stats_raw = load_fixture("docker-stats.jsonl");
    let inspect_raw = load_fixture("docker-inspect.json");

    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if inv.arguments.iter().any(|a| a == "ps") {
            return Ok(ps_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "stats") {
            return Ok(stats_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "inspect") {
            return Ok(inspect_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "prune") {
            return Ok("Total reclaimed space: 12.4MB\n".to_string());
        }
        Ok(String::new())
    });

    let engine = CLIContainerEngine::docker(
        "colima-dev",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    let containers = engine.list_containers().await.expect("ps");
    engine.start_container("c1").await.expect("start");
    engine.stop_container("c1").await.expect("stop");
    engine.restart_container("c1").await.expect("restart");
    engine.pause_container("c1").await.expect("pause");
    engine.unpause_container("c1").await.expect("unpause");
    engine.kill_container("c1").await.expect("kill");
    engine.remove_container("c1", false).await.expect("rm");
    engine.remove_container("c1", true).await.expect("rm -f");
    let stats = engine.container_stats().await.expect("stats");
    let inspect = engine.inspect_container("c1").await.expect("inspect");
    let pruned = engine.prune_containers().await.expect("prune");

    assert_eq!(containers.len(), 4);
    assert_eq!(stats.len(), 2);
    assert_eq!(inspect.name, "web");
    assert_eq!(pruned, "Total reclaimed space: 12.4MB");

    let invs = runner.invocations();
    assert!(
        invs.iter()
            .all(|i| i.executable == Path::new("/opt/homebrew/bin/docker"))
    );
    let args: Vec<Vec<String>> = invs.iter().map(|i| i.arguments.clone()).collect();
    assert_eq!(
        args,
        vec![
            vec!["--context", "colima-dev", "ps", "-a", "--format", "{{json .}}"],
            vec!["--context", "colima-dev", "start", "c1"],
            vec!["--context", "colima-dev", "stop", "c1"],
            vec!["--context", "colima-dev", "restart", "c1"],
            vec!["--context", "colima-dev", "pause", "c1"],
            vec!["--context", "colima-dev", "unpause", "c1"],
            vec!["--context", "colima-dev", "kill", "c1"],
            vec!["--context", "colima-dev", "rm", "c1"],
            vec!["--context", "colima-dev", "rm", "-f", "c1"],
            vec!["--context", "colima-dev", "stats", "--no-stream", "--format", "{{json .}}"],
            vec!["--context", "colima-dev", "inspect", "c1"],
            vec!["--context", "colima-dev", "container", "prune", "-f"],
        ]
    );

    assert_eq!(invs[0].timeout, Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT));
    assert_eq!(invs[1].timeout, None);
    assert_eq!(invs[9].timeout, Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT));
    assert_eq!(invs[10].timeout, Some(ContainerEngineSupport::DEFAULT_QUERY_TIMEOUT));
}

#[tokio::test]
async fn image_commands_run_container_and_streams_forward_expected_args() {
    let images_raw = load_fixture("docker-images.jsonl");
    let history_raw = load_fixture("docker-history.jsonl");
    let df_raw = load_fixture("docker-system-df.jsonl");
    let image_inspect_json = r#"[{"Id":"sha256:abc","Architecture":"arm64","Os":"linux","Created":"2026-12-01","Config":{"Env":["A=1"]}}]"#.to_string();

    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if inv.arguments.iter().any(|a| a == "images") {
            return Ok(images_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "history") {
            return Ok(history_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "df") {
            return Ok(df_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "inspect") {
            return Ok(image_inspect_json.clone());
        }
        if inv.arguments.iter().any(|a| a == "prune") {
            return Ok("Total reclaimed space: 14.2MB\n".to_string());
        }
        if inv.arguments.iter().any(|a| a == "run") {
            return Ok("new_container_id\n".to_string());
        }
        Ok(String::new())
    });
    runner.set_stream_handler(|_, args| {
        CommandStream::from_results(vec![Ok(format!("stream: {}", args.join(" ")))])
    });

    let engine = CLIContainerEngine::docker(
        "colima",
        runner.clone(),
        MockBinaryLocator::default_live(),
    );

    let images = engine.list_images().await.expect("images");
    let inspect = engine.inspect_image("nginx:1.25-alpine").await.expect("inspect");
    let history = engine.image_history("nginx:1.25-alpine").await.expect("history");
    let df = engine.system_disk_usage().await.expect("df");
    engine
        .tag_image("nginx:1.25-alpine", "mynginx:dev")
        .await
        .expect("tag");
    engine.remove_image("img1", false).await.expect("rmi");
    engine.remove_image("img1", true).await.expect("rmi -f");
    let prune_dangling = engine.prune_images(false).await.expect("prune dangling");
    let prune_all = engine.prune_images(true).await.expect("prune all");
    let container_id = engine
        .run_container(&RunContainerConfig {
            image: "nginx:1.25-alpine".to_string(),
            name: "web-test".to_string(),
            ..Default::default()
        })
        .await
        .expect("run");

    let mut log_lines = Vec::new();
    let mut log_stream = engine.stream_logs("c1", 250, true);
    while let Some(item) = log_stream.next().await {
        log_lines.push(item.expect("log line"));
    }

    let mut pull_lines = Vec::new();
    let mut pull_stream = engine.pull_image("nginx:latest");
    while let Some(item) = pull_stream.next().await {
        pull_lines.push(item.expect("pull line"));
    }

    assert_eq!(images.len(), 3);
    assert_eq!(inspect.architecture, "arm64");
    assert_eq!(history.len(), 3);
    assert_eq!(df.len(), 4);
    assert_eq!(prune_dangling, "Total reclaimed space: 14.2MB");
    assert_eq!(prune_all, "Total reclaimed space: 14.2MB");
    assert_eq!(container_id, "new_container_id");
    assert_eq!(
        log_lines,
        vec!["stream: --context colima logs -f --tail 250 --timestamps c1"]
    );
    assert_eq!(pull_lines, vec!["stream: --context colima pull nginx:latest"]);

    let args: Vec<Vec<String>> = runner.invocations().into_iter().map(|i| i.arguments).collect();
    assert_eq!(
        args,
        vec![
            vec!["--context", "colima", "images", "--format", "{{json .}}"],
            vec!["--context", "colima", "image", "inspect", "nginx:1.25-alpine"],
            vec!["--context", "colima", "history", "nginx:1.25-alpine", "--format", "{{json .}}"],
            vec!["--context", "colima", "system", "df", "--format", "{{json .}}"],
            vec!["--context", "colima", "tag", "nginx:1.25-alpine", "mynginx:dev"],
            vec!["--context", "colima", "rmi", "img1"],
            vec!["--context", "colima", "rmi", "-f", "img1"],
            vec!["--context", "colima", "image", "prune", "-f"],
            vec!["--context", "colima", "image", "prune", "-a", "-f"],
            vec!["--context", "colima", "run", "-d", "--name", "web-test", "nginx:1.25-alpine"],
            vec!["--context", "colima", "logs", "-f", "--tail", "250", "--timestamps", "c1"],
            vec!["--context", "colima", "pull", "nginx:latest"],
        ]
    );
}

#[test]
fn exec_shell_applescript_safely_escapes_context_and_container_id() {
    let engine = CLIContainerEngine::docker(
        r#"colima-"dev"#,
        MockRunner::new(),
        MockBinaryLocator::default_live(),
    );
    let script = engine.exec_shell_applescript(r#"web'1\test"#);

    assert!(script.contains(r#"tell application "Terminal""#));
    assert!(script.contains("'/opt/homebrew/bin/docker' --context"));
    assert!(script.contains("exec -it"));
    assert!(script.contains("bash"));
    assert!(script.contains("exec sh"));
    assert!(script.contains(r#"colima-\"dev"#));
    assert!(script.contains(r#"web'\\''1\\test"#));
}

#[tokio::test]
async fn throws_binary_not_found_when_docker_missing() {
    let locator = MockBinaryLocator::with_paths(Some("/opt/homebrew/bin/colima"), None);
    let engine = CLIContainerEngine::docker("colima", MockRunner::new(), locator);

    assert!(matches!(
        engine.list_containers().await,
        Err(CommandError::BinaryNotFound { ref name, .. }) if name == "docker"
    ));

    let mut pull_stream = engine.pull_image("nginx:latest");
    let first = pull_stream.next().await.expect("error item");
    assert!(matches!(
        first,
        Err(CommandError::BinaryNotFound { ref name, .. }) if name == "docker"
    ));
}
