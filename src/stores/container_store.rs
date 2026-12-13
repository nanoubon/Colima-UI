use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::AbortHandle;
use uuid::Uuid;

use crate::core::error::CommandError;
use crate::models::container::{Container, ContainerInspectInfo, ContainerStats};
use crate::services::container_engine::ContainerEngine;
use crate::services::terminal_launcher::TerminalLauncher;
use crate::stores::profile_store::{AppleScriptRunner, RepaintCallback};

/// Filter options for the container table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContainerFilter {
    #[default]
    All,
    Running,
    Stopped,
}

impl ContainerFilter {
    pub const ALL: [ContainerFilter; 3] = [Self::All, Self::Running, Self::Stopped];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Running => "Running",
            Self::Stopped => "Stopped",
        }
    }
}

/// Visual grouping of containers by Compose project or Standalone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerGroup {
    pub id: String,
    pub title: String,
    pub is_compose_project: bool,
    pub containers: Vec<Container>,
}

pub struct ContainerStoreState {
    pub containers: Vec<Container>,
    pub stats_by_id: HashMap<String, ContainerStats>,
    pub stats_history: HashMap<String, Vec<ContainerStats>>,
    pub in_flight_ids: HashSet<String>,
    pub search_text: String,
    pub filter: ContainerFilter,
    pub selected_ids: HashSet<String>,
    pub inspected_container_id: Option<String>,
    pub inspect_info: Option<ContainerInspectInfo>,
    pub log_lines: Vec<String>,
    pub follow_logs: bool,
    pub is_streaming_logs: bool,
    pub is_loading: bool,
    pub has_loaded_once: bool,
    pub last_error: Option<String>,
    pub last_prune_notice: Option<String>,
    pub active_profile_name: Option<String>,

    config_generation: u64,
    engine: Option<Arc<dyn ContainerEngine>>,
    polling_task: Option<AbortHandle>,
    log_stream_task: Option<AbortHandle>,
    active_log_stream_id: Option<Uuid>,
}

impl ContainerStoreState {
    pub fn filtered_containers(&self) -> Vec<Container> {
        let query = self.search_text.trim().to_ascii_lowercase();
        self.containers
            .iter()
            .filter(|container| {
                match self.filter {
                    ContainerFilter::All => {}
                    ContainerFilter::Running => {
                        if !container.is_running() {
                            return false;
                        }
                    }
                    ContainerFilter::Stopped => {
                        if container.is_running() {
                            return false;
                        }
                    }
                }
                if query.is_empty() {
                    return true;
                }
                container.display_name().to_ascii_lowercase().contains(&query)
                    || container.image.to_ascii_lowercase().contains(&query)
                    || container.id.to_ascii_lowercase().contains(&query)
                    || container.status.to_ascii_lowercase().contains(&query)
                    || container
                        .compose_project()
                        .is_some_and(|p| p.to_ascii_lowercase().contains(&query))
            })
            .cloned()
            .collect()
    }

    pub fn grouped_containers(&self) -> Vec<ContainerGroup> {
        let mut compose_buckets: HashMap<String, Vec<Container>> = HashMap::new();
        let mut standalone = Vec::new();

        for container in self.filtered_containers() {
            if let Some(project) = container.compose_project() {
                compose_buckets
                    .entry(project.to_string())
                    .or_default()
                    .push(container);
            } else {
                standalone.push(container);
            }
        }

        let mut sorted_projects: Vec<String> = compose_buckets.keys().cloned().collect();
        sorted_projects.sort_by(|lhs, rhs| {
            let cmp = lhs.to_ascii_lowercase().cmp(&rhs.to_ascii_lowercase());
            if cmp != Ordering::Equal {
                cmp
            } else {
                lhs.cmp(rhs)
            }
        });

        let mut groups: Vec<ContainerGroup> = sorted_projects
            .into_iter()
            .filter_map(|project| {
                let items = compose_buckets.remove(&project)?;
                if items.is_empty() {
                    None
                } else {
                    Some(ContainerGroup {
                        id: format!("compose:{project}"),
                        title: project,
                        is_compose_project: true,
                        containers: items,
                    })
                }
            })
            .collect();

        if !standalone.is_empty() {
            groups.push(ContainerGroup {
                id: "standalone".to_string(),
                title: "Standalone".to_string(),
                is_compose_project: false,
                containers: standalone,
            });
        }

        groups
    }

    pub fn running_containers(&self) -> Vec<Container> {
        self.containers
            .iter()
            .filter(|c| c.is_running())
            .cloned()
            .collect()
    }

    pub fn has_active_actions(&self) -> bool {
        !self.in_flight_ids.is_empty()
    }

    pub fn active_container_images(&self) -> HashSet<String> {
        self.containers
            .iter()
            .map(|c| c.image.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn is_in_flight(&self, id: &str) -> bool {
        self.in_flight_ids.contains(id)
    }
}

/// Holds container list, live stats, 60-sample sparkline history, log streaming, and in-flight locks.
pub struct ContainerStore {
    state: Arc<Mutex<ContainerStoreState>>,
    polling_interval: Duration,
    applescript_runner: AppleScriptRunner,
    repaint: Option<RepaintCallback>,
}

impl ContainerStore {
    pub const MAX_STATS_HISTORY_SAMPLES: usize = 60;
    const MAX_LOG_LINES: usize = 2000;
    const PRUNE_IN_FLIGHT_KEY: &'static str = "__prune_containers__";

    pub fn new(polling_interval: Duration, repaint: Option<RepaintCallback>) -> Arc<Self> {
        Arc::new(Self {
            state: Arc::new(Mutex::new(ContainerStoreState {
                containers: Vec::new(),
                stats_by_id: HashMap::new(),
                stats_history: HashMap::new(),
                in_flight_ids: HashSet::new(),
                search_text: String::new(),
                filter: ContainerFilter::All,
                selected_ids: HashSet::new(),
                inspected_container_id: None,
                inspect_info: None,
                log_lines: Vec::new(),
                follow_logs: true,
                is_streaming_logs: false,
                is_loading: false,
                has_loaded_once: false,
                last_error: None,
                last_prune_notice: None,
                active_profile_name: None,
                config_generation: 0,
                engine: None,
                polling_task: None,
                log_stream_task: None,
                active_log_stream_id: None,
            })),
            polling_interval,
            applescript_runner: Arc::new(|script| {
                TerminalLauncher::run_applescript(script).map_err(|e| e.to_string())
            }),
            repaint,
        })
    }

    pub fn with_applescript_runner(
        polling_interval: Duration,
        applescript_runner: AppleScriptRunner,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Arc::new(Mutex::new(ContainerStoreState {
                containers: Vec::new(),
                stats_by_id: HashMap::new(),
                stats_history: HashMap::new(),
                in_flight_ids: HashSet::new(),
                search_text: String::new(),
                filter: ContainerFilter::All,
                selected_ids: HashSet::new(),
                inspected_container_id: None,
                inspect_info: None,
                log_lines: Vec::new(),
                follow_logs: true,
                is_streaming_logs: false,
                is_loading: false,
                has_loaded_once: false,
                last_error: None,
                last_prune_notice: None,
                active_profile_name: None,
                config_generation: 0,
                engine: None,
                polling_task: None,
                log_stream_task: None,
                active_log_stream_id: None,
            })),
            polling_interval,
            applescript_runner,
            repaint: None,
        })
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, ContainerStoreState> {
        self.state.lock().expect("container store mutex poisoned")
    }

    fn notify_repaint(&self) {
        if let Some(cb) = &self.repaint {
            cb();
        }
    }

    pub fn dismiss_error(&self) {
        self.state().last_error = None;
        self.notify_repaint();
    }

    pub fn configure(&self, profile_name: Option<&str>, engine: Option<Arc<dyn ContainerEngine>>) {
        let normalized = profile_name.map(|s| s.trim().to_string());
        let mut st = self.state();

        let same_profile = normalized == st.active_profile_name;
        let same_engine_presence = engine.is_some() == st.engine.is_some();
        let same_context = engine.as_ref().map(|e| e.context_label())
            == st.engine.as_ref().map(|e| e.context_label());
        let same_caps = engine.as_ref().map(|e| e.capabilities())
            == st.engine.as_ref().map(|e| e.capabilities());

        st.engine = engine;
        if same_profile && same_engine_presence && same_context && same_caps {
            return;
        }

        st.active_profile_name = normalized;
        st.config_generation += 1;
        st.has_loaded_once = false;
        if let Some(handle) = st.log_stream_task.take() {
            handle.abort();
        }
        st.active_log_stream_id = None;
        st.is_streaming_logs = false;
        st.containers.clear();
        st.stats_by_id.clear();
        st.stats_history.clear();
        st.selected_ids.clear();
        st.inspected_container_id = None;
        st.inspect_info = None;
        st.log_lines.clear();
        st.last_error = None;
        st.last_prune_notice = None;
        drop(st);
        self.notify_repaint();
    }

    pub async fn refresh(&self, silent: bool) {
        let (engine, should_show_loading, generation_at_start) = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                st.containers.clear();
                st.stats_by_id.clear();
                st.selected_ids.clear();
                return;
            };
            let should_show_loading = !silent || !st.has_loaded_once;
            let gen_at_start = st.config_generation;
            if should_show_loading {
                st.is_loading = true;
            }
            (engine, should_show_loading, gen_at_start)
        };
        self.notify_repaint();

        let result = engine.list_containers().await;

        {
            let mut st = self.state();
            if st.config_generation != generation_at_start {
                return;
            }
            if should_show_loading {
                st.is_loading = false;
            }
            match result {
                Ok(fetched) => {
                    if st.containers != fetched {
                        st.containers = fetched.clone();
                    }
                    Self::prune_stale_state_locked(&mut st, &fetched);
                    st.has_loaded_once = true;
                }
                Err(CommandError::Cancelled { .. }) => {}
                Err(err) => {
                    st.has_loaded_once = true;
                    let msg = err.to_string();
                    if st.last_error.as_deref() != Some(msg.as_str()) {
                        st.last_error = Some(msg);
                    }
                }
            }
        }
        self.notify_repaint();
    }

    pub async fn refresh_stats(&self) {
        let (engine, generation_at_start) = {
            let st = self.state();
            let Some(engine) = st.engine.clone() else {
                return;
            };
            (engine, st.config_generation)
        };

        match engine.container_stats().await {
            Ok(snapshots) => {
                let mut st = self.state();
                if st.config_generation != generation_at_start {
                    return;
                }
                let mut next_stats_by_id = HashMap::new();
                for snapshot in snapshots {
                    let key = Self::resolve_container_key(&st.containers, &snapshot);
                    next_stats_by_id.insert(key.clone(), snapshot.clone());
                    let history = st.stats_history.entry(key).or_default();
                    history.push(snapshot);
                    if history.len() > Self::MAX_STATS_HISTORY_SAMPLES {
                        let excess = history.len() - Self::MAX_STATS_HISTORY_SAMPLES;
                        history.drain(0..excess);
                    }
                }
                if st.stats_by_id != next_stats_by_id {
                    st.stats_by_id = next_stats_by_id;
                }
                drop(st);
                self.notify_repaint();
            }
            Err(CommandError::Cancelled { .. }) => {}
            Err(err) => {
                tracing::error!("Container stats refresh failed: {err}");
            }
        }
    }

    pub async fn start(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.start_container(&cid).await
        })
        .await;
    }

    pub async fn stop(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.stop_container(&cid).await
        })
        .await;
    }

    pub async fn restart(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.restart_container(&cid).await
        })
        .await;
    }

    pub async fn pause(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.pause_container(&cid).await
        })
        .await;
    }

    pub async fn unpause(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.unpause_container(&cid).await
        })
        .await;
    }

    pub async fn kill(&self, id: &str) {
        let id = id.to_string();
        self.run_container_action(&id, |engine, cid| async move {
            engine.kill_container(&cid).await
        })
        .await;
    }

    pub async fn remove(&self, id: &str, force: bool) {
        let id_owned = id.to_string();
        let res = self
            .run_container_action_with_result(&id_owned, |engine, cid| async move {
                engine.remove_container(&cid, force).await
            })
            .await;
        if res {
            self.cleanup_removed_container(id);
        }
    }

    pub async fn start_group(&self, group: &ContainerGroup) {
        let targets: Vec<Container> = group
            .containers
            .iter()
            .filter(|c| !c.is_running())
            .cloned()
            .collect();
        let paused_ids: HashSet<String> = targets
            .iter()
            .filter(|c| c.is_paused())
            .map(|c| c.id.clone())
            .collect();
        let ids: Vec<String> = targets.into_iter().map(|c| c.id).collect();
        self.run_batch_action(ids, move |engine, id| {
            let is_paused = paused_ids.contains(&id);
            async move {
                if is_paused {
                    engine.unpause_container(&id).await
                } else {
                    engine.start_container(&id).await
                }
            }
        })
        .await;
    }

    pub async fn stop_group(&self, group: &ContainerGroup) {
        let ids: Vec<String> = group
            .containers
            .iter()
            .filter(|c| c.is_running() || c.is_paused())
            .map(|c| c.id.clone())
            .collect();
        self.run_batch_action(ids, |engine, id| async move {
            engine.stop_container(&id).await
        })
        .await;
    }

    pub async fn remove_group(&self, group: &ContainerGroup) {
        let force_map: HashMap<String, bool> = group
            .containers
            .iter()
            .map(|c| (c.id.clone(), c.is_running() || c.is_paused()))
            .collect();
        let ids: Vec<String> = group.containers.iter().map(|c| c.id.clone()).collect();
        self.run_batch_action(ids, move |engine, id| {
            let force = *force_map.get(&id).unwrap_or(&false);
            async move {
                engine.remove_container(&id, force).await?;
                Ok(())
            }
        })
        .await;
        for id in group.containers.iter().map(|c| &c.id) {
            self.cleanup_removed_container(id);
        }
    }

    pub async fn stop_selected(&self) {
        let ids: Vec<String> = {
            let st = self.state();
            st.containers
                .iter()
                .filter(|c| st.selected_ids.contains(&c.id) && (c.is_running() || c.is_paused()))
                .map(|c| c.id.clone())
                .collect()
        };
        self.run_batch_action(ids, |engine, id| async move {
            engine.stop_container(&id).await
        })
        .await;
    }

    pub async fn remove_selected(&self) {
        let (ids, force_map) = {
            let st = self.state();
            let ids: Vec<String> = st.selected_ids.iter().cloned().collect();
            let force_map: HashMap<String, bool> = st
                .containers
                .iter()
                .map(|c| (c.id.clone(), c.is_running() || c.is_paused()))
                .collect();
            (ids, force_map)
        };
        self.run_batch_action(ids.clone(), move |engine, id| {
            let force = *force_map.get(&id).unwrap_or(&false);
            async move { engine.remove_container(&id, force).await }
        })
        .await;
        for id in ids {
            self.cleanup_removed_container(&id);
        }
    }

    pub async fn prune_containers(&self) {
        let engine = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return;
            };
            if !st.in_flight_ids.insert(Self::PRUNE_IN_FLIGHT_KEY.to_string()) {
                return;
            }
            engine
        };
        self.notify_repaint();

        let result = engine.prune_containers().await;
        {
            let mut st = self.state();
            st.in_flight_ids.remove(Self::PRUNE_IN_FLIGHT_KEY);
            match result {
                Ok(notice) => {
                    st.last_prune_notice = Some(if notice.is_empty() {
                        "Pruned stopped containers.".to_string()
                    } else {
                        notice
                    });
                }
                Err(CommandError::Cancelled { .. }) => return,
                Err(err) => {
                    st.last_error = Some(err.to_string());
                }
            }
        }
        self.refresh(false).await;
    }

    pub async fn select_for_inspection(&self, id: Option<&str>) {
        self.stop_log_stream();
        {
            let mut st = self.state();
            st.log_lines.clear();
            st.inspect_info = None;
            st.inspected_container_id = id.map(str::to_string);
        }
        self.notify_repaint();

        if let Some(id) = id {
            self.load_inspect(id).await;
        }
    }

    pub async fn load_inspect(&self, id: &str) {
        let engine = {
            let st = self.state();
            match st.engine.clone() {
                Some(e) => e,
                None => return,
            }
        };

        match engine.inspect_container(id).await {
            Ok(info) => {
                let mut st = self.state();
                if st.inspected_container_id.is_none()
                    || st.inspected_container_id.as_deref() == Some(id)
                {
                    st.inspect_info = Some(info);
                }
                drop(st);
                self.notify_repaint();
            }
            Err(CommandError::Cancelled { .. }) => {}
            Err(err) => {
                self.state().last_error = Some(err.to_string());
                self.notify_repaint();
            }
        }
    }

    pub fn start_log_stream(self: &Arc<Self>, id: &str, rt: &tokio::runtime::Handle) {
        self.stop_log_stream();
        let engine = {
            let st = self.state();
            match st.engine.clone() {
                Some(e) => e,
                None => return,
            }
        };

        let stream_id = Uuid::new_v4();
        {
            let mut st = self.state();
            st.active_log_stream_id = Some(stream_id);
            st.is_streaming_logs = true;
        }
        self.notify_repaint();

        let store = Arc::clone(self);
        let cid = id.to_string();
        let handle = rt.spawn(async move {
            let mut stream = engine.stream_logs(&cid, 500, true);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(line) => {
                        let mut st = store.state();
                        if st.active_log_stream_id != Some(stream_id) {
                            break;
                        }
                        st.log_lines.push(line);
                        if st.log_lines.len() > Self::MAX_LOG_LINES {
                            let excess = st.log_lines.len() - Self::MAX_LOG_LINES;
                            st.log_lines.drain(0..excess);
                        }
                        drop(st);
                        store.notify_repaint();
                    }
                    Err(CommandError::Cancelled { .. }) => break,
                    Err(err) => {
                        let mut st = store.state();
                        if st.active_log_stream_id == Some(stream_id) {
                            st.last_error = Some(err.to_string());
                        }
                        break;
                    }
                }
            }
            let mut st = store.state();
            if st.active_log_stream_id == Some(stream_id) {
                st.is_streaming_logs = false;
                st.log_stream_task = None;
                st.active_log_stream_id = None;
            }
            drop(st);
            store.notify_repaint();
        });

        self.state().log_stream_task = Some(handle.abort_handle());
    }

    pub fn stop_log_stream(&self) {
        {
            let mut st = self.state();
            if let Some(handle) = st.log_stream_task.take() {
                handle.abort();
            }
            st.active_log_stream_id = None;
            st.is_streaming_logs = false;
        }
        self.notify_repaint();
    }

    pub fn clear_logs(&self) {
        self.state().log_lines.clear();
        self.notify_repaint();
    }

    pub fn open_shell(&self, id: &str) {
        let engine = {
            let st = self.state();
            match st.engine.clone() {
                Some(e) => e,
                None => return,
            }
        };
        let script = engine.exec_shell_applescript(id);
        if let Err(err) = (self.applescript_runner)(&script) {
            self.state().last_error = Some(err);
            self.notify_repaint();
        }
    }

    pub fn start_polling(self: &Arc<Self>, rt: &tokio::runtime::Handle) {
        {
            let st = self.state();
            if st.polling_task.is_some() {
                return;
            }
        }
        let store = Arc::clone(self);
        let interval = self.polling_interval;
        let handle = rt.spawn(async move {
            loop {
                let silent = store.state().has_loaded_once;
                store.refresh(silent).await;
                store.refresh_stats().await;
                tokio::time::sleep(interval).await;
            }
        });
        self.state().polling_task = Some(handle.abort_handle());
    }

    pub fn stop_polling(&self) {
        if let Some(handle) = self.state().polling_task.take() {
            handle.abort();
        }
    }

    async fn run_container_action<F, Fut>(&self, id: &str, operation: F)
    where
        F: FnOnce(Arc<dyn ContainerEngine>, String) -> Fut,
        Fut: std::future::Future<Output = Result<(), CommandError>>,
    {
        let _ = self.run_container_action_with_result(id, operation).await;
    }

    async fn run_container_action_with_result<F, Fut>(&self, id: &str, operation: F) -> bool
    where
        F: FnOnce(Arc<dyn ContainerEngine>, String) -> Fut,
        Fut: std::future::Future<Output = Result<(), CommandError>>,
    {
        let engine = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return false;
            };
            if !st.in_flight_ids.insert(id.to_string()) {
                return false;
            }
            engine
        };
        self.notify_repaint();

        let result = operation(engine, id.to_string()).await;
        let succeeded = match result {
            Ok(()) => true,
            Err(CommandError::Cancelled { .. }) => {
                self.state().in_flight_ids.remove(id);
                return false;
            }
            Err(err) => {
                self.state().last_error = Some(err.to_string());
                false
            }
        };
        self.state().in_flight_ids.remove(id);
        self.refresh(false).await;
        succeeded
    }

    async fn run_batch_action<F, Fut>(&self, ids: Vec<String>, operation: F)
    where
        F: Fn(Arc<dyn ContainerEngine>, String) -> Fut,
        Fut: std::future::Future<Output = Result<(), CommandError>>,
    {
        let (engine, eligible) = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return;
            };
            let eligible: Vec<String> = ids
                .into_iter()
                .filter(|id| !st.in_flight_ids.contains(id))
                .collect();
            if eligible.is_empty() {
                return;
            }
            for id in &eligible {
                st.in_flight_ids.insert(id.clone());
            }
            (engine, eligible)
        };
        self.notify_repaint();

        let mut errors = Vec::new();
        for id in &eligible {
            match operation(engine.clone(), id.clone()).await {
                Ok(()) | Err(CommandError::Cancelled { .. }) => {}
                Err(err) => errors.push(err.to_string()),
            }
        }

        {
            let mut st = self.state();
            for id in &eligible {
                st.in_flight_ids.remove(id);
            }
            if !errors.is_empty() {
                st.last_error = Some(errors.join("\n"));
            }
        }
        self.refresh(false).await;
    }

    fn resolve_container_key(containers: &[Container], snapshot: &ContainerStats) -> String {
        if let Some(exact) = containers.iter().find(|c| c.id == snapshot.container_id) {
            return exact.id.clone();
        }
        if let Some(prefix_match) = containers.iter().find(|c| {
            c.id.starts_with(&snapshot.container_id) || snapshot.container_id.starts_with(&c.id)
        }) {
            return prefix_match.id.clone();
        }
        if !snapshot.name.is_empty()
            && let Some(name_match) = containers
                .iter()
                .find(|c| c.display_name() == snapshot.name)
        {
            return name_match.id.clone();
        }
        snapshot.container_id.clone()
    }

    fn prune_stale_state_locked(st: &mut ContainerStoreState, latest: &[Container]) {
        let valid_ids: HashSet<&str> = latest.iter().map(|c| c.id.as_str()).collect();
        st.selected_ids.retain(|id| valid_ids.contains(id.as_str()));
        st.stats_history
            .retain(|id, _| valid_ids.contains(id.as_str()));
        st.stats_by_id
            .retain(|id, _| valid_ids.contains(id.as_str()));

        if let Some(ref inspected) = st.inspected_container_id
            && !valid_ids.contains(inspected.as_str())
        {
            if let Some(handle) = st.log_stream_task.take() {
                handle.abort();
            }
            st.active_log_stream_id = None;
            st.is_streaming_logs = false;
            st.inspected_container_id = None;
            st.inspect_info = None;
            st.log_lines.clear();
        }
    }

    fn cleanup_removed_container(&self, id: &str) {
        let mut st = self.state();
        st.selected_ids.remove(id);
        st.stats_by_id.remove(id);
        st.stats_history.remove(id);
        if st.inspected_container_id.as_deref() == Some(id) {
            if let Some(handle) = st.log_stream_task.take() {
                handle.abort();
            }
            st.active_log_stream_id = None;
            st.is_streaming_logs = false;
            st.inspected_container_id = None;
            st.inspect_info = None;
            st.log_lines.clear();
        }
    }
}
