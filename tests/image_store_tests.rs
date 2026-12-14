mod common;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use colima_ui::core::command_runner::CommandStream;
use colima_ui::core::error::CommandError;
use colima_ui::models::container::{
    Container, ContainerInspectInfo, ContainerStats, RunContainerConfig,
};
use colima_ui::models::image::{
    DockerImage, DockerVolume, ImageHistoryLayer, ImageInspectInfo, SystemDiskUsage,
};
use colima_ui::services::cli_container_engine::CLIContainerEngine;
use colima_ui::services::container_engine::{ContainerEngine, ContainerEngineCapabilities};
use colima_ui::stores::image_store::{ImageStore, UsageFilter};
use common::{MockBinaryLocator, MockRunner, load_fixture};

struct StubImageEngine {
    capabilities: ContainerEngineCapabilities,
    context_label: String,
    images: Mutex<Vec<DockerImage>>,
    disk_usage: Mutex<Vec<SystemDiskUsage>>,
    volumes: Mutex<Vec<DockerVolume>>,
    inspect_info: Mutex<Option<ImageInspectInfo>>,
    history_layers: Mutex<Vec<ImageHistoryLayer>>,
    pull_lines: Mutex<Vec<String>>,
    pull_delay: Mutex<Option<Duration>>,
    list_error: Mutex<Option<CommandError>>,
    action_error: Mutex<Option<CommandError>>,
    failing_removals: Mutex<HashSet<String>>,
    remove_delay: Mutex<Option<Duration>>,
    prune_notice: Mutex<String>,

    list_call_count: Mutex<usize>,
    pull_calls: Mutex<Vec<String>>,
    remove_calls: Mutex<Vec<(String, bool)>>,
    tag_calls: Mutex<Vec<(String, String)>>,
    prune_all_unused_calls: Mutex<Vec<bool>>,
    remove_volume_calls: Mutex<Vec<String>>,
    run_configs: Mutex<Vec<RunContainerConfig>>,
}

impl StubImageEngine {
    fn new(capabilities: ContainerEngineCapabilities, context_label: &str) -> Arc<Self> {
        Arc::new(Self {
            capabilities,
            context_label: context_label.to_string(),
            images: Mutex::new(Vec::new()),
            disk_usage: Mutex::new(Vec::new()),
            volumes: Mutex::new(Vec::new()),
            inspect_info: Mutex::new(None),
            history_layers: Mutex::new(Vec::new()),
            pull_lines: Mutex::new(Vec::new()),
            pull_delay: Mutex::new(None),
            list_error: Mutex::new(None),
            action_error: Mutex::new(None),
            failing_removals: Mutex::new(HashSet::new()),
            remove_delay: Mutex::new(None),
            prune_notice: Mutex::new("Total reclaimed space: 42MB".to_string()),
            list_call_count: Mutex::new(0),
            pull_calls: Mutex::new(Vec::new()),
            remove_calls: Mutex::new(Vec::new()),
            tag_calls: Mutex::new(Vec::new()),
            prune_all_unused_calls: Mutex::new(Vec::new()),
            remove_volume_calls: Mutex::new(Vec::new()),
            run_configs: Mutex::new(Vec::new()),
        })
    }
}

#[async_trait]
impl ContainerEngine for StubImageEngine {
    fn capabilities(&self) -> ContainerEngineCapabilities {
        self.capabilities
    }

    fn context_label(&self) -> &str {
        &self.context_label
    }

    async fn list_containers(&self) -> Result<Vec<Container>, CommandError> {
        Ok(Vec::new())
    }
    async fn start_container(&self, _id: &str) -> Result<(), CommandError> {
        Ok(())
    }
    async fn stop_container(&self, _id: &str) -> Result<(), CommandError> {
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
    async fn remove_container(&self, _id: &str, _force: bool) -> Result<(), CommandError> {
        Ok(())
    }
    fn stream_logs(&self, _id: &str, _tail: usize, _ts: bool) -> CommandStream {
        CommandStream::from_results(Vec::new())
    }
    async fn container_stats(&self) -> Result<Vec<ContainerStats>, CommandError> {
        Ok(Vec::new())
    }
    async fn inspect_container(&self, id: &str) -> Result<ContainerInspectInfo, CommandError> {
        Ok(ContainerInspectInfo {
            id: id.to_string(),
            name: id.to_string(),
            image: String::new(),
            created: String::new(),
            env: Vec::new(),
            mounts: Vec::new(),
            ports: Vec::new(),
            networks: Vec::new(),
            labels: Default::default(),
        })
    }
    async fn prune_containers(&self) -> Result<String, CommandError> {
        Ok(String::new())
    }
    fn exec_shell_applescript(&self, _id: &str) -> String {
        String::new()
    }

    async fn list_images(&self) -> Result<Vec<DockerImage>, CommandError> {
        *self.list_call_count.lock().unwrap() += 1;
        if let Some(err) = self.list_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.images.lock().unwrap().clone())
    }

    fn pull_image(&self, reference: &str) -> CommandStream {
        self.pull_calls.lock().unwrap().push(reference.to_string());
        let lines = self.pull_lines.lock().unwrap().clone();
        let delay = *self.pull_delay.lock().unwrap();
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

    async fn remove_image(&self, id: &str, force: bool) -> Result<(), CommandError> {
        self.remove_calls
            .lock()
            .unwrap()
            .push((id.to_string(), force));
        let delay = *self.remove_delay.lock().unwrap();
        if let Some(d) = delay {
            tokio::time::sleep(d).await;
        }
        if self.failing_removals.lock().unwrap().contains(id) {
            return Err(CommandError::Failed {
                command: "rmi".to_string(),
                exit_code: 1,
                stderr: format!("{id} is in use"),
            });
        }
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(())
    }

    async fn tag_image(&self, source: &str, target: &str) -> Result<(), CommandError> {
        self.tag_calls
            .lock()
            .unwrap()
            .push((source.to_string(), target.to_string()));
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(())
    }

    async fn inspect_image(&self, id: &str) -> Result<ImageInspectInfo, CommandError> {
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        if let Some(info) = self.inspect_info.lock().unwrap().clone() {
            return Ok(info);
        }
        Ok(ImageInspectInfo {
            id: id.to_string(),
            architecture: "arm64".to_string(),
            os: "linux".to_string(),
            created: "2026-12-11T10:00:00Z".to_string(),
            env: vec!["PATH=/usr/local/sbin:/usr/local/bin".to_string()],
            entrypoint: vec!["/docker-entrypoint.sh".to_string()],
            cmd: vec!["nginx".to_string(), "-g".to_string(), "daemon off;".to_string()],
            exposed_ports: vec!["80/tcp".to_string()],
        })
    }

    async fn image_history(&self, _id: &str) -> Result<Vec<ImageHistoryLayer>, CommandError> {
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.history_layers.lock().unwrap().clone())
    }

    async fn prune_images(&self, all_unused: bool) -> Result<String, CommandError> {
        self.prune_all_unused_calls.lock().unwrap().push(all_unused);
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.prune_notice.lock().unwrap().clone())
    }

    async fn system_disk_usage(&self) -> Result<Vec<SystemDiskUsage>, CommandError> {
        Ok(self.disk_usage.lock().unwrap().clone())
    }

    async fn list_volumes(&self) -> Result<Vec<DockerVolume>, CommandError> {
        Ok(self.volumes.lock().unwrap().clone())
    }

    async fn remove_volume(&self, name: &str) -> Result<(), CommandError> {
        self.remove_volume_calls
            .lock()
            .unwrap()
            .push(name.to_string());
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        if self.failing_removals.lock().unwrap().contains(name) {
            return Err(CommandError::Failed {
                command: "volume rm".to_string(),
                exit_code: 1,
                stderr: format!("{name} is in use"),
            });
        }
        self.volumes.lock().unwrap().retain(|v| v.name != name);
        Ok(())
    }

    async fn prune_volumes(&self) -> Result<String, CommandError> {
        Ok(self.prune_notice.lock().unwrap().clone())
    }

    async fn run_container(&self, config: &RunContainerConfig) -> Result<String, CommandError> {
        self.run_configs.lock().unwrap().push(config.clone());
        if let Some(err) = self.action_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok("new-container-id".to_string())
    }
}

#[tokio::test]
async fn marks_in_use_images_across_exact_tags_implicit_latest_and_ids() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.images.lock().unwrap() = vec![
        DockerImage::new("sha256:aaa111222333", "nginx", "latest", "42MB", "2 days ago"),
        DockerImage::new("sha256:bbb111222333", "postgres", "16-alpine", "238MB", "3 weeks ago"),
        DockerImage::new("sha256:ccc111222333", "redis", "7-alpine", "35MB", "1 week ago"),
        DockerImage::new("sha256:ddd111222333", "<none>", "<none>", "12MB", "5 days ago"),
    ];
    *engine.disk_usage.lock().unwrap() = vec![
        SystemDiskUsage {
            usage_type: "Images".to_string(),
            total_count: "4".to_string(),
            active: "2".to_string(),
            size: "327MB".to_string(),
            reclaimable: "47MB (14%)".to_string(),
        },
        SystemDiskUsage {
            usage_type: "Containers".to_string(),
            total_count: "2".to_string(),
            active: "2".to_string(),
            size: "20MB".to_string(),
            reclaimable: "0B".to_string(),
        },
    ];

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    let active: HashSet<String> = ["nginx", "postgres:16-alpine"]
        .into_iter()
        .map(str::to_string)
        .collect();
    store.refresh(active, false).await;

    {
        let st = store.state();
        assert!(st.images.iter().find(|i| i.repository == "nginx").unwrap().in_use);
        assert!(st.images.iter().find(|i| i.repository == "postgres").unwrap().in_use);
        assert!(!st.images.iter().find(|i| i.repository == "redis").unwrap().in_use);
        assert!(!st.images.iter().find(|i| i.is_dangling()).unwrap().in_use);
        assert!(
            st.total_disk_summary()
                .contains("Images: 327MB (47MB (14%) reclaimable)")
        );
    }

    let id_set: HashSet<String> = ["bbb111222333".to_string()].into_iter().collect();
    store.sync_in_use(id_set);
    {
        let mut st = store.state();
        assert!(!st.images.iter().find(|i| i.repository == "nginx").unwrap().in_use);
        assert!(st.images.iter().find(|i| i.repository == "postgres").unwrap().in_use);
        st.search_text = "redis".to_string();
        let filtered: Vec<String> = st
            .filtered_images()
            .into_iter()
            .map(|i| i.repository)
            .collect();
        assert_eq!(filtered, vec!["redis"]);
    }
}

#[tokio::test]
async fn streams_pull_progress_and_refreshes_images_on_completion() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.pull_lines.lock().unwrap() = vec![
        "latest: Pulling from library/nginx".to_string(),
        "a1b2c3d4e5f6: Downloading [==>   ] 10MB/20MB".to_string(),
        "a1b2c3d4e5f6: Pull complete".to_string(),
        "Status: Downloaded newer image for nginx:latest".to_string(),
    ];
    *engine.pull_delay.lock().unwrap() = Some(Duration::from_millis(15));
    *engine.images.lock().unwrap() = vec![DockerImage::new(
        "sha256:111222333444",
        "nginx",
        "latest",
        "42MB",
        "1 second ago",
    )];

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.state().pull_reference = "nginx:latest".to_string();
    store.start_pull(None, &tokio::runtime::Handle::current());

    assert!(store.state().is_pulling);
    assert!(store.state().has_active_actions());

    tokio::time::sleep(Duration::from_millis(150)).await;

    let st = store.state();
    assert!(!st.is_pulling);
    assert!(!st.has_active_actions());
    assert_eq!(
        st.pull_progress.as_ref().and_then(|p| p.overall_fraction()),
        Some(1.0)
    );
    assert_eq!(
        st.pull_progress.as_ref().map(|p| p.last_line.as_str()),
        Some("Status: Downloaded newer image for nginx:latest")
    );
    assert_eq!(st.images.len(), 1);
    assert_eq!(*engine.pull_calls.lock().unwrap(), vec!["nginx:latest"]);
}

#[tokio::test]
async fn cancelling_active_pull_clears_progress_and_skips_refresh() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.pull_lines.lock().unwrap() = vec![
        "a1b2c3d4e5f6: Downloading [==>   ] 5MB/50MB".to_string(),
        "a1b2c3d4e5f6: Downloading [====> ] 15MB/50MB".to_string(),
        "a1b2c3d4e5f6: Pull complete".to_string(),
    ];
    *engine.pull_delay.lock().unwrap() = Some(Duration::from_millis(80));

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.start_pull(Some("ubuntu:24.04"), &tokio::runtime::Handle::current());

    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(store.state().is_pulling);

    store.cancel_pull();
    assert!(!store.state().is_pulling);
    assert!(store.state().pull_progress.is_none());

    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(*engine.list_call_count.lock().unwrap(), 0);
    assert!(store.state().images.is_empty());
    assert!(store.state().last_error.is_none());
}

#[tokio::test]
async fn lists_volumes_on_refresh_and_drops_removed_volume() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.volumes.lock().unwrap() = vec![
        DockerVolume::new("pgdata", "local", false),
        DockerVolume::new("cache", "local", false),
    ];

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;
    let names: Vec<String> = store
        .state()
        .volumes
        .iter()
        .map(|v| v.name.clone())
        .collect();
    assert_eq!(names, vec!["pgdata", "cache"]);

    store.remove_volume("pgdata").await;
    assert_eq!(*engine.remove_volume_calls.lock().unwrap(), vec!["pgdata"]);
    let names_after: Vec<String> = store
        .state()
        .volumes
        .iter()
        .map(|v| v.name.clone())
        .collect();
    assert_eq!(names_after, vec!["cache"]);
    assert!(
        !store
            .state()
            .is_in_flight(&ImageStore::volume_in_flight_key("pgdata"))
    );
}

#[tokio::test]
async fn enforces_in_flight_lock_on_removal_and_validates_tags() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.images.lock().unwrap() = vec![DockerImage::new(
        "sha256:aaa111",
        "nginx",
        "latest",
        "42MB",
        "1 day ago",
    )];
    *engine.remove_delay.lock().unwrap() = Some(Duration::from_millis(150));

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;

    let store_clone = store.clone();
    let first_remove = tokio::spawn(async move {
        store_clone.remove("sha256:aaa111", false).await;
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(store.state().is_in_flight("sha256:aaa111"));

    store.remove("sha256:aaa111", false).await;
    first_remove.await.expect("first remove");

    assert!(!store.state().is_in_flight("sha256:aaa111"));
    assert_eq!(engine.remove_calls.lock().unwrap().len(), 1);

    assert!(!store.tag("nginx:latest", "invalid tag with spaces").await);
    assert!(store.state().last_error.is_some());
    assert!(engine.tag_calls.lock().unwrap().is_empty());
    store.dismiss_error();

    assert!(store.tag("nginx:latest", "myrepo/nginx:v1").await);
    assert!(store.state().last_error.is_none());
    let tags = engine.tag_calls.lock().unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].1, "myrepo/nginx:v1");
}

#[tokio::test]
async fn loads_inspect_history_prunes_runs_container_and_hides_df_on_nerdctl() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::nerdctl(), "work");
    *engine.history_layers.lock().unwrap() = vec![ImageHistoryLayer {
        id: "sha256:layer1".to_string(),
        created_by: r#"CMD ["nginx"]"#.to_string(),
        created_since: "2 weeks ago".to_string(),
        size: "0B".to_string(),
        comment: String::new(),
    }];

    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("containerd-profile"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;
    assert!(store.state().total_disk_summary().is_empty());

    store.load_inspect_and_history("sha256:img1").await;
    {
        let st = store.state();
        assert_eq!(st.inspected_image_id.as_deref(), Some("sha256:img1"));
        assert_eq!(
            st.inspect_info.as_ref().map(|i| i.architecture.as_str()),
            Some("arm64")
        );
        assert_eq!(st.history_layers.len(), 1);
    }

    store.prune_dangling().await;
    store.prune_unused().await;
    assert_eq!(*engine.prune_all_unused_calls.lock().unwrap(), vec![false, true]);
    assert_eq!(
        store.state().last_prune_notice.as_deref(),
        Some("Total reclaimed space: 42MB")
    );

    let invalid_run = RunContainerConfig {
        image: String::new(),
        ..Default::default()
    };
    assert!(!store.run_container(&invalid_run).await);
    assert!(store.state().last_error.is_some());
    store.dismiss_error();

    let valid_run = RunContainerConfig {
        image: "nginx:latest".to_string(),
        name: "web".to_string(),
        ..Default::default()
    };
    assert!(store.run_container(&valid_run).await);
    assert_eq!(engine.run_configs.lock().unwrap().len(), 1);

    *engine.list_error.lock().unwrap() = Some(CommandError::Failed {
        command: "colima nerdctl images".to_string(),
        exit_code: 1,
        stderr: "socket closed".to_string(),
    });
    store.refresh(HashSet::new(), false).await;
    assert!(
        store
            .state()
            .last_error
            .as_deref()
            .is_some_and(|m| m.contains("socket closed"))
    );
}

#[tokio::test]
async fn filters_images_by_search_and_usage() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.images.lock().unwrap() = vec![
        DockerImage::new("sha256:aaa111222333", "nginx", "latest", "42MB", "2 days ago"),
        DockerImage::new("sha256:bbb111222333", "postgres", "16-alpine", "238MB", "3 weeks ago"),
    ];
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    store.refresh(HashSet::from(["nginx:latest".to_string()]), false).await;

    let mut st = store.state();
    assert_eq!(st.filtered_images().len(), 2);
    st.image_filter = UsageFilter::InUse;
    assert_eq!(st.filtered_images().len(), 1);
    assert_eq!(st.filtered_images()[0].repository, "nginx");
    st.image_filter = UsageFilter::Unused;
    assert_eq!(st.filtered_images()[0].repository, "postgres");
    st.search_text = "ngi".to_string();
    assert!(st.filtered_images().is_empty());
}

#[tokio::test]
async fn filters_volumes_by_name_driver_and_usage() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.volumes.lock().unwrap() = vec![
        DockerVolume::new("pgdata", "local", true),
        DockerVolume::new("cache", "local", false),
    ];
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    store.refresh(HashSet::new(), false).await;

    let mut st = store.state();
    assert_eq!(st.filtered_volumes().len(), 2);
    st.volume_search_text = "PG".to_string();
    assert_eq!(st.filtered_volumes().len(), 1);
    st.volume_search_text.clear();
    st.volume_filter = UsageFilter::Unused;
    assert_eq!(st.filtered_volumes()[0].name, "cache");
    st.volume_filter = UsageFilter::InUse;
    assert_eq!(st.filtered_volumes()[0].name, "pgdata");
    st.volume_search_text = "local".to_string();
    assert_eq!(st.filtered_volumes().len(), 1);
}

#[tokio::test]
async fn bulk_removes_selected_images_and_keeps_failures_selected() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.images.lock().unwrap() = vec![
        DockerImage::new("sha256:aaa111222333", "nginx", "latest", "42MB", "2 days ago"),
        DockerImage::new("sha256:bbb111222333", "postgres", "16-alpine", "238MB", "3 weeks ago"),
        DockerImage::new("sha256:ccc111222333", "redis", "7-alpine", "35MB", "1 week ago"),
    ];
    engine
        .failing_removals
        .lock()
        .unwrap()
        .insert("postgres:16-alpine".to_string());
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;
    {
        let mut st = store.state();
        st.selected_image_refs.insert("nginx:latest".to_string());
        st.selected_image_refs.insert("postgres:16-alpine".to_string());
        st.selected_image_refs.insert("gone:1".to_string());
    }
    store.remove_selected_images().await;

    let calls = engine.remove_calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2);
    assert!(calls.contains(&("nginx:latest".to_string(), false)));
    assert!(calls.contains(&("postgres:16-alpine".to_string(), false)));
    let st = store.state();
    assert_eq!(
        st.selected_image_refs,
        HashSet::from(["postgres:16-alpine".to_string()])
    );
    let err = st.last_error.clone().unwrap();
    assert!(err.contains("postgres:16-alpine"), "{err}");
    assert!(!err.contains("nginx"), "{err}");
    assert!(st.in_flight_ids.is_empty());
}

#[tokio::test]
async fn bulk_removes_selected_volumes_and_keeps_failures_selected() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.volumes.lock().unwrap() = vec![
        DockerVolume::new("pgdata", "local", true),
        DockerVolume::new("cache", "local", false),
        DockerVolume::new("logs", "local", false),
    ];
    engine.failing_removals.lock().unwrap().insert("pgdata".to_string());
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;
    {
        let mut st = store.state();
        st.selected_volume_names.insert("pgdata".to_string());
        st.selected_volume_names.insert("cache".to_string());
    }
    store.remove_selected_volumes().await;

    let mut calls = engine.remove_volume_calls.lock().unwrap().clone();
    calls.sort();
    assert_eq!(calls, vec!["cache", "pgdata"]);
    let st = store.state();
    assert_eq!(st.selected_volume_names, HashSet::from(["pgdata".to_string()]));
    assert!(st.last_error.clone().unwrap().contains("pgdata"));
    let names: Vec<_> = st.volumes.iter().map(|v| v.name.clone()).collect();
    assert_eq!(names, vec!["pgdata", "logs"]);
    assert!(st.in_flight_ids.is_empty());
}
#[tokio::test]
async fn bulk_remove_ignores_selected_items_hidden_by_filter() {
    let engine = StubImageEngine::new(ContainerEngineCapabilities::docker(), "colima");
    *engine.volumes.lock().unwrap() = vec![
        DockerVolume::new("pgdata", "local", false),
        DockerVolume::new("cache", "local", false),
    ];
    *engine.images.lock().unwrap() = vec![
        DockerImage::new("sha256:aaa111222333", "nginx", "latest", "42MB", "2 days ago"),
        DockerImage::new("sha256:bbb111222333", "redis", "7-alpine", "35MB", "1 week ago"),
    ];
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine.clone()));
    store.refresh(HashSet::new(), false).await;
    {
        let mut st = store.state();
        st.selected_volume_names.insert("pgdata".to_string());
        st.selected_volume_names.insert("cache".to_string());
        st.volume_search_text = "cache".to_string();
        st.selected_image_refs.insert("nginx:latest".to_string());
        st.selected_image_refs.insert("redis:7-alpine".to_string());
        st.search_text = "redis".to_string();
        assert_eq!(st.visible_selected_volume_names().len(), 1);
        assert_eq!(st.visible_selected_image_refs().len(), 1);
    }
    store.remove_selected_volumes().await;
    store.remove_selected_images().await;
    assert_eq!(engine.remove_volume_calls.lock().unwrap().clone(), vec!["cache"]);
    let calls = engine.remove_calls.lock().unwrap().clone();
    assert_eq!(calls, vec![("redis:7-alpine".to_string(), false)]);
    let st = store.state();
    assert!(st.selected_volume_names.contains("pgdata"));
    assert!(st.selected_image_refs.contains("nginx:latest"));
}

#[tokio::test]
async fn bulk_remove_reports_partial_success_and_skips_busy_images() {
    let runner = MockRunner::new();
    runner.set_run_handler(|inv| {
        let args = &inv.arguments;
        if args.iter().any(|a| a == "images") {
            return Ok(load_fixture("docker-images.jsonl"));
        }
        if args.iter().any(|a| a == "rmi") && args.iter().any(|a| a == "postgres:16-alpine") {
            return Err(CommandError::Failed {
                command: "docker rmi".to_string(),
                exit_code: 1,
                stderr: "image is being used by a container".to_string(),
            });
        }
        Ok(String::new())
    });
    let engine = Arc::new(CLIContainerEngine::docker(
        "colima",
        runner.clone(),
        MockBinaryLocator::default_live(),
    ));
    let store = ImageStore::new(Duration::from_secs(3), None);
    store.configure(Some("default"), Some(engine));
    store.refresh(HashSet::new(), false).await;

    let dangling = "sha256:ccc1112223334445556667778889990001112223334445556667778889990003";
    {
        let mut st = store.state();
        st.selected_image_refs.extend(
            ["nginx:1.25-alpine", "postgres:16-alpine", dangling].map(String::from),
        );
        // Already being removed by another action: not selectable and not counted.
        st.in_flight_ids.insert(dangling.to_string());
        assert_eq!(
            st.visible_selected_image_refs(),
            HashSet::from(["nginx:1.25-alpine", "postgres:16-alpine"].map(String::from))
        );
    }
    store.remove_selected_images().await;

    let removals: Vec<Vec<String>> = runner
        .invocations()
        .into_iter()
        .map(|i| i.arguments)
        .filter(|a| a.iter().any(|x| x == "rmi"))
        .collect();
    assert_eq!(removals.len(), 2, "{removals:?}");
    assert!(removals.iter().all(|a| !a.contains(&dangling.to_string())));
    let st = store.state();
    let notice = st.last_prune_notice.clone().unwrap_or_default();
    assert!(notice.contains("Removed 1 of 2"), "{notice}");
    assert!(st.selected_image_refs.contains("postgres:16-alpine"));
    assert!(!st.selected_image_refs.contains("nginx:1.25-alpine"));
}
