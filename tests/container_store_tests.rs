mod common;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use colima_ui::core::command_runner::{CommandRunner, CommandStream, ProcessRunner};
use colima_ui::core::error::CommandError;
use colima_ui::models::container::{
    Container, ContainerEnvVar, ContainerInspectInfo, ContainerState, ContainerStats,
    RunContainerConfig,
};
use colima_ui::models::image::{
    DockerImage, DockerVolume, ImageHistoryLayer, ImageInspectInfo, SystemDiskUsage,
};
use colima_ui::services::cli_container_engine::CLIContainerEngine;
use colima_ui::services::container_engine::{ContainerEngine, ContainerEngineCapabilities};
use colima_ui::stores::container_store::{ContainerFilter, ContainerStore};
use common::{MockBinaryLocator, MockRunner, load_fixture};

struct StubContainerEngine {
    capabilities: ContainerEngineCapabilities,
    context_label: String,
    containers: Mutex<Vec<Container>>,
    stats_batches: Mutex<VecDeque<Vec<ContainerStats>>>,
    inspect_info: Mutex<Option<ContainerInspectInfo>>,
    list_error: Mutex<Option<CommandError>>,
    action_error: Mutex<Option<CommandError>>,
    prune_notice: Mutex<String>,
    stop_delay: Mutex<Option<Duration>>,
    log_lines: Mutex<Vec<String>>,
    log_delay: Mutex<Option<Duration>>,
    list_via_sleeping_process: Mutex<bool>,
    list_delay: Mutex<Option<Duration>>,

    list_call_count: Mutex<usize>,
    start_calls: Mutex<Vec<String>>,
    stop_calls: Mutex<Vec<String>>,
    remove_calls: Mutex<Vec<(String, bool)>>,
    prune_call_count: Mutex<usize>,
}

impl StubContainerEngine {
    fn new(context_label: &str) -> Arc<Self> {
        Arc::new(Self {
            capabilities: ContainerEngineCapabilities::docker(),
            context_label: context_label.to_string(),
            containers: Mutex::new(Vec::new()),
            stats_batches: Mutex::new(VecDeque::new()),
            inspect_info: Mutex::new(None),
            list_error: Mutex::new(None),
            action_error: Mutex::new(None),
            prune_notice: Mutex::new("Total reclaimed space: 12.4MB".to_string()),
            stop_delay: Mutex::new(None),
            log_lines: Mutex::new(Vec::new()),
            log_delay: Mutex::new(None),
            list_via_sleeping_process: Mutex::new(false),
            list_delay: Mutex::new(None),
            list_call_count: Mutex::new(0),
            start_calls: Mutex::new(Vec::new()),
            stop_calls: Mutex::new(Vec::new()),
            remove_calls: Mutex::new(Vec::new()),
            prune_call_count: Mutex::new(0),
        })
    }
}

#[async_trait]
impl ContainerEngine for StubContainerEngine {
    fn capabilities(&self) -> ContainerEngineCapabilities {
        self.capabilities
    }

    fn context_label(&self) -> &str {
        &self.context_label
    }

    async fn list_containers(&self) -> Result<Vec<Container>, CommandError> {
        *self.list_call_count.lock().unwrap() += 1;
        if *self.list_via_sleeping_process.lock().unwrap() {
            let _ = ProcessRunner::default()
                .run(Path::new("/bin/sleep"), &["10".to_string()], None)
                .await?;
        }
        let delay = *self.list_delay.lock().unwrap();
        if let Some(d) = delay {
            tokio::time::sleep(d).await;
        }
        if let Some(err) = self.list_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.containers.lock().unwrap().clone())
    }

    async fn start_container(&self, id: &str) -> Result<(), CommandError> {
        self.start_calls.lock().unwrap().push(id.to_string());
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(())
    }

    async fn stop_container(&self, id: &str) -> Result<(), CommandError> {
        self.stop_calls.lock().unwrap().push(id.to_string());
        let delay = *self.stop_delay.lock().unwrap();
        if let Some(d) = delay {
            tokio::time::sleep(d).await;
        }
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(())
    }

    async fn restart_container(&self, _id: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn pause_container(&self, _id: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn unpause_container(&self, _id: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn kill_container(&self, _id: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn remove_container(&self, id: &str, force: bool) -> Result<(), CommandError> {
        self.remove_calls
            .lock()
            .unwrap()
            .push((id.to_string(), force));
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(())
    }

    fn stream_logs(&self, _container_id: &str, _tail: usize, _timestamps: bool) -> CommandStream {
        let lines = self.log_lines.lock().unwrap().clone();
        let delay = *self.log_delay.lock().unwrap();
        let (tx, rx) = tokio::sync::mpsc::channel(lines.len().max(1));
        let handle = tokio::spawn(async move {
            for line in lines {
                if tx.send(Ok(line)).await.is_err() {
                    break;
                }
                if let Some(d) = delay {
                    tokio::time::sleep(d).await;
                }
            }
        });
        CommandStream::from_parts(rx, Some(handle.abort_handle()))
    }

    async fn container_stats(&self) -> Result<Vec<ContainerStats>, CommandError> {
        let mut batches = self.stats_batches.lock().unwrap();
        Ok(batches.pop_front().unwrap_or_default())
    }

    async fn inspect_container(&self, id: &str) -> Result<ContainerInspectInfo, CommandError> {
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        if let Some(info) = self.inspect_info.lock().unwrap().clone() {
            return Ok(info);
        }
        Ok(ContainerInspectInfo {
            id: id.to_string(),
            name: format!("container-{id}"),
            image: "nginx:latest".to_string(),
            created: "2026-12-11T10:00:00Z".to_string(),
            env: vec![ContainerEnvVar::new("API_KEY", "secret")],
            mounts: Vec::new(),
            ports: vec!["8080:80/tcp".to_string()],
            networks: Vec::new(),
            labels: HashMap::new(),
        })
    }

    async fn prune_containers(&self) -> Result<String, CommandError> {
        *self.prune_call_count.lock().unwrap() += 1;
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.prune_notice.lock().unwrap().clone())
    }

    fn exec_shell_applescript(&self, container_id: &str) -> String {
        format!("tell application \"Terminal\" to do script \"docker exec -it {container_id} sh\"")
    }

    async fn list_images(&self) -> Result<Vec<DockerImage>, CommandError> {
        Ok(Vec::new())
    }

    fn pull_image(&self, _reference: &str) -> CommandStream {
        CommandStream::from_results(Vec::new())
    }

    async fn remove_image(&self, _id: &str, _force: bool) -> Result<(), CommandError> {
        Ok(())
    }

    async fn tag_image(&self, _source: &str, _target: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn inspect_image(&self, id: &str) -> Result<ImageInspectInfo, CommandError> {
        Ok(ImageInspectInfo {
            id: id.to_string(),
            architecture: "arm64".to_string(),
            os: "linux".to_string(),
            created: String::new(),
            env: Vec::new(),
            entrypoint: Vec::new(),
            cmd: Vec::new(),
            exposed_ports: Vec::new(),
        })
    }

    async fn image_history(&self, _id: &str) -> Result<Vec<ImageHistoryLayer>, CommandError> {
        Ok(Vec::new())
    }

    async fn prune_images(&self, _all_unused: bool) -> Result<String, CommandError> {
        Ok(String::new())
    }

    async fn system_disk_usage(&self) -> Result<Vec<SystemDiskUsage>, CommandError> {
        Ok(Vec::new())
    }

    async fn list_volumes(&self) -> Result<Vec<DockerVolume>, CommandError> {
        Ok(Vec::new())
    }

    async fn remove_volume(&self, _name: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn prune_volumes(&self) -> Result<String, CommandError> {
        Ok(String::new())
    }

    async fn run_container(&self, _config: &RunContainerConfig) -> Result<String, CommandError> {
        Ok(String::new())
    }
}

fn make_container(id: &str, name: &str, image: &str, state: ContainerState, project: Option<&str>) -> Container {
    let mut labels = HashMap::new();
    if let Some(proj) = project {
        labels.insert("com.docker.compose.project".to_string(), proj.to_string());
    }
    Container {
        id: id.to_string(),
        names: name.to_string(),
        image: image.to_string(),
        state,
        status: String::new(),
        ports_raw: String::new(),
        published_ports: Vec::new(),
        labels,
        created_at: String::new(),
    }
}

#[tokio::test]
async fn groups_compose_projects_alphabetically_and_standalone_last() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![
        make_container("c1", "orphan", "alpine:3.19", ContainerState::Exited, None),
        make_container("c2", "zeta-api", "node:20", ContainerState::Running, Some("zeta")),
        make_container("c3", "alpha-web", "nginx:alpine", ContainerState::Running, Some("alpha")),
        make_container("c4", "alpha-db", "postgres:16", ContainerState::Paused, Some("alpha")),
    ];

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    store.refresh(false).await;

    {
        let st = store.state();
        let groups = st.grouped_containers();
        let titles: Vec<&str> = groups.iter().map(|g| g.title.as_str()).collect();
        let flags: Vec<bool> = groups.iter().map(|g| g.is_compose_project).collect();
        let alpha_ids: Vec<&str> = groups[0].containers.iter().map(|c| c.id.as_str()).collect();
        let running_ids: Vec<String> = st.running_containers().into_iter().map(|c| c.id).collect();
        assert_eq!(titles, vec!["alpha", "zeta", "Standalone"]);
        assert_eq!(flags, vec![true, true, false]);
        assert_eq!(alpha_ids, vec!["c3", "c4"]);
        assert_eq!(running_ids, vec!["c2", "c3"]);
        let expected_images: HashSet<String> = [
            "alpine:3.19",
            "node:20",
            "nginx:alpine",
            "postgres:16",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        assert_eq!(st.active_container_images(), expected_images);
    }

    store.state().filter = ContainerFilter::Running;
    {
        let st = store.state();
        let titles: Vec<String> = st.grouped_containers().into_iter().map(|g| g.title).collect();
        let filtered: Vec<String> = st.filtered_containers().into_iter().map(|c| c.id).collect();
        assert_eq!(titles, vec!["alpha", "zeta"]);
        assert_eq!(filtered, vec!["c2", "c3"]);
    }

    store.state().filter = ContainerFilter::Stopped;
    {
        let st = store.state();
        let filtered: Vec<String> = st.filtered_containers().into_iter().map(|c| c.id).collect();
        assert_eq!(filtered, vec!["c1", "c4"]);
    }

    {
        let mut st = store.state();
        st.filter = ContainerFilter::All;
        st.search_text = "postgres".to_string();
        let filtered: Vec<String> = st.filtered_containers().into_iter().map(|c| c.id).collect();
        assert_eq!(filtered, vec!["c4"]);
    }
}

#[tokio::test]
async fn caps_stats_history_at_60_samples_per_container() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![make_container(
        "c1",
        "web",
        "nginx",
        ContainerState::Running,
        None,
    )];

    for idx in 1..=65 {
        engine
            .stats_batches
            .lock()
            .unwrap()
            .push_back(vec![ContainerStats {
                container_id: "c1".to_string(),
                name: "web".to_string(),
                cpu_percent: idx as f64,
                mem_usage_bytes: idx * 1024,
                mem_limit_bytes: 1_048_576,
                mem_usage_raw: format!("{idx}KiB / 1MiB"),
                mem_percent: idx as f64 / 10.0,
                net_io: "0B / 0B".to_string(),
                block_io: "0B / 0B".to_string(),
                pids: "1".to_string(),
                timestamp: Utc::now(),
            }]);
    }

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    store.refresh(false).await;

    for _ in 1..=65 {
        store.refresh_stats().await;
    }

    let st = store.state();
    let history = st.stats_history.get("c1").expect("history");
    assert_eq!(history.len(), 60);
    assert_eq!(history.first().map(|s| s.cpu_percent), Some(6.0));
    assert_eq!(history.last().map(|s| s.cpu_percent), Some(65.0));
    assert_eq!(st.stats_by_id.get("c1").map(|s| s.cpu_percent), Some(65.0));
}

#[tokio::test]
async fn in_flight_lock_prevents_concurrent_duplicate_container_action() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![make_container(
        "c1",
        "web",
        "nginx",
        ContainerState::Running,
        None,
    )];
    *engine.stop_delay.lock().unwrap() = Some(Duration::from_millis(150));

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(false).await;

    let store_clone = store.clone();
    let first_stop = tokio::spawn(async move {
        store_clone.stop("c1").await;
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(store.state().is_in_flight("c1"));
    assert!(store.state().has_active_actions());

    store.stop("c1").await;
    first_stop.await.expect("first stop");

    assert!(!store.state().is_in_flight("c1"));
    assert!(!store.state().has_active_actions());
    assert_eq!(*engine.stop_calls.lock().unwrap(), vec!["c1"]);
}

#[tokio::test]
async fn handles_group_actions_bulk_selection_and_prune_notices() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![
        make_container("c1", "web", "nginx", ContainerState::Running, Some("app")),
        make_container("c2", "worker", "busybox", ContainerState::Exited, Some("app")),
    ];

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(false).await;

    let app_group = store.state().grouped_containers()[0].clone();
    store.start_group(&app_group).await;
    assert_eq!(*engine.start_calls.lock().unwrap(), vec!["c2"]);

    store.stop_group(&app_group).await;
    assert_eq!(*engine.stop_calls.lock().unwrap(), vec!["c1"]);

    {
        let mut st = store.state();
        st.selected_ids.insert("c1".to_string());
        st.selected_ids.insert("c2".to_string());
    }
    store.remove_selected().await;
    assert!(store.state().selected_ids.is_empty());
    let removes = engine.remove_calls.lock().unwrap().clone();
    assert_eq!(removes.len(), 2);
    assert!(removes.contains(&("c1".to_string(), true)));
    assert!(removes.contains(&("c2".to_string(), false)));

    store.prune_containers().await;
    assert_eq!(*engine.prune_call_count.lock().unwrap(), 1);
    assert_eq!(
        store.state().last_prune_notice.as_deref(),
        Some("Total reclaimed space: 12.4MB")
    );
}

#[tokio::test]
async fn loads_inspection_streams_clears_logs_and_runs_shell_applescript() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![make_container(
        "c1",
        "web",
        "nginx",
        ContainerState::Running,
        None,
    )];
    *engine.log_lines.lock().unwrap() = vec![
        "2026-12-11T10:00:00Z line 1".to_string(),
        "2026-12-11T10:00:01Z line 2".to_string(),
    ];

    let executed_scripts = Arc::new(Mutex::new(Vec::new()));
    let scripts_clone = executed_scripts.clone();
    let store = ContainerStore::with_applescript_runner(
        Duration::from_secs(3),
        Arc::new(move |script| {
            scripts_clone.lock().unwrap().push(script.to_string());
            Ok(())
        }),
    );
    store.configure(Some("default"), Some(engine));
    store.refresh(false).await;

    store.select_for_inspection(Some("c1")).await;
    assert_eq!(
        store.state().inspected_container_id.as_deref(),
        Some("c1")
    );
    assert_eq!(
        store.state().inspect_info.as_ref().map(|i| i.id.as_str()),
        Some("c1")
    );

    store.start_log_stream("c1", &tokio::runtime::Handle::current());
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        store.state().log_lines,
        vec![
            "2026-12-11T10:00:00Z line 1",
            "2026-12-11T10:00:01Z line 2",
        ]
    );
    store.stop_log_stream();
    assert!(!store.state().is_streaming_logs);
    store.clear_logs();
    assert!(store.state().log_lines.is_empty());

    store.open_shell("c1");
    let scripts = executed_scripts.lock().unwrap();
    assert_eq!(scripts.len(), 1);
    assert!(scripts[0].contains("c1"));
}

#[tokio::test]
async fn captures_errors_preserves_state_on_identical_configure_and_polls() {
    let engine = StubContainerEngine::new("colima");
    *engine.containers.lock().unwrap() = vec![make_container(
        "c1",
        "web",
        "nginx",
        ContainerState::Running,
        None,
    )];

    let store = ContainerStore::new(Duration::from_millis(40), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(false).await;
    assert_eq!(store.state().containers.len(), 1);

    let same_engine = StubContainerEngine::new("colima");
    store.configure(Some("default"), Some(same_engine.clone()));
    assert_eq!(store.state().containers.len(), 1);

    *same_engine.action_error.lock().unwrap() = Some(CommandError::Failed {
        command: "docker stop c1".to_string(),
        exit_code: 1,
        stderr: "permission denied".to_string(),
    });
    store.stop("c1").await;
    assert!(
        store
            .state()
            .last_error
            .as_deref()
            .is_some_and(|m| m.contains("permission denied"))
    );
    assert!(!store.state().is_in_flight("c1"));

    store.dismiss_error();
    assert!(store.state().last_error.is_none());

    store.configure(Some("default"), None);
    assert!(store.state().containers.is_empty());

    store.configure(Some("default"), Some(engine.clone()));
    let before_count = *engine.list_call_count.lock().unwrap();
    store.start_polling(&tokio::runtime::Handle::current());
    tokio::time::sleep(Duration::from_millis(100)).await;
    store.stop_polling();
    let after_count = *engine.list_call_count.lock().unwrap();
    assert!(after_count > before_count);
}

#[tokio::test]
async fn cancelling_refresh_mid_command_does_not_surface_error_banner() {
    let engine = StubContainerEngine::new("colima");
    *engine.list_via_sleeping_process.lock().unwrap() = true;

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));

    let store_clone = store.clone();
    let handle = tokio::spawn(async move {
        store_clone.refresh(false).await;
    });
    tokio::time::sleep(Duration::from_millis(120)).await;
    handle.abort();
    let _ = handle.await;

    assert_eq!(*engine.list_call_count.lock().unwrap(), 1);
    assert!(store.state().last_error.is_none());
}

#[tokio::test]
async fn stale_refresh_after_profile_switch_is_dropped_and_keeps_new_spinner() {
    let slow_old = StubContainerEngine::new("colima-a");
    *slow_old.containers.lock().unwrap() = vec![make_container(
        "from-a",
        "a",
        "nginx",
        ContainerState::Running,
        None,
    )];
    *slow_old.list_delay.lock().unwrap() = Some(Duration::from_millis(300));

    let slow_new = StubContainerEngine::new("colima-b");
    *slow_new.list_delay.lock().unwrap() = Some(Duration::from_millis(600));

    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("a"), Some(slow_old));
    let store_old = store.clone();
    let old_refresh = tokio::spawn(async move {
        store_old.refresh(false).await;
    });
    tokio::time::sleep(Duration::from_millis(50)).await;

    store.configure(Some("b"), Some(slow_new));
    let store_new = store.clone();
    let new_refresh = tokio::spawn(async move {
        store_new.refresh(false).await;
    });
    old_refresh.await.expect("old refresh");

    assert!(store.state().containers.is_empty());
    assert!(store.state().is_loading);
    new_refresh.await.expect("new refresh");
    assert!(!store.state().is_loading);
}

#[tokio::test]
async fn failed_inspect_sets_panel_error_and_retry_clears_it() {
    const ID: &str = "a1b2c3d4e5f678901234567890abcdef1234567890abcdef1234567890abcdef";
    let inspect_fails = Arc::new(AtomicBool::new(true));
    let fails = inspect_fails.clone();
    let inspect_raw = load_fixture("docker-inspect.json");
    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if !inv.arguments.iter().any(|a| a == "inspect") {
            return Ok(String::new());
        }
        if fails.load(Ordering::SeqCst) {
            return Err(CommandError::Failed {
                command: "docker inspect".to_string(),
                exit_code: 1,
                stderr: "Error: No such container".to_string(),
            });
        }
        Ok(inspect_raw.clone())
    });
    let engine = Arc::new(CLIContainerEngine::docker(
        "colima",
        runner,
        MockBinaryLocator::default_live(),
    ));
    let store = ContainerStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));

    store.select_for_inspection(Some(ID)).await;
    {
        let st = store.state();
        assert!(st.inspect_info.is_none());
        assert!(
            st.inspect_error
                .as_deref()
                .is_some_and(|m| m.contains("No such container")),
            "{:?}",
            st.inspect_error
        );
        assert!(st.last_error.is_none(), "inspect errors belong to the panel, not the page banner");
    }

    store.select_for_inspection(None).await;
    assert!(store.state().inspect_error.is_none());

    store.select_for_inspection(Some(ID)).await;
    assert!(store.state().inspect_error.is_some());

    inspect_fails.store(false, Ordering::SeqCst);
    store.load_inspect(ID).await;
    let st = store.state();
    assert!(st.inspect_error.is_none());
    assert_eq!(st.inspect_info.as_ref().map(|i| i.id.as_str()), Some(ID));
}
