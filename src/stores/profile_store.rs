use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::AbortHandle;

use crate::core::binary_locator::{BinaryKind, BinaryLocating, BinaryResolution};
use crate::core::command_runner::{CommandRunner, ProcessRunner};
use crate::core::error::CommandError;
use crate::models::container::Container;
use crate::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use crate::models::profile_create::ProfileCreateConfig;
use crate::services::cli_container_engine::CLIContainerEngine;
use crate::services::colima_service::{ColimaService, ColimaServicing};
use crate::services::container_engine::ContainerEngine;
use crate::services::terminal_launcher::TerminalLauncher;

pub type RepaintCallback = Arc<dyn Fn() + Send + Sync>;
pub type AppleScriptRunner = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SidebarSelection {
    Overview(String),
    Containers(String),
    Images(String),
}

impl SidebarSelection {
    pub fn profile_name(&self) -> &str {
        match self {
            Self::Overview(name) | Self::Containers(name) | Self::Images(name) => name,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ProfileTab {
    #[default]
    Overview,
    Config,
    Logs,
}

impl ProfileTab {
    pub const ALL: [ProfileTab; 3] = [Self::Overview, Self::Config, Self::Logs];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Config => "Config",
            Self::Logs => "Logs",
        }
    }
}

pub struct ProfileStoreState {
    pub profiles: Vec<ColimaProfile>,
    pub docker_contexts: Vec<DockerContext>,
    pub binary_resolution: BinaryResolution,
    pub in_flight_profiles: HashSet<String>,
    /// Profiles whose `colima start` is still running and that `colima list` may not report yet.
    /// Merged into `profiles` so the new profile is selectable and its start log visible.
    pub creating_profiles: Vec<ColimaProfile>,
    pub is_loading: bool,
    pub last_error: Option<String>,

    pub sidebar_selection: Option<SidebarSelection>,
    pub selected_profile_tab: ProfileTab,
    pub show_new_profile_sheet: bool,
    pub config_drafts: HashMap<String, String>,

    pub status_by_profile: HashMap<String, ColimaStatus>,
    pub logs_by_profile: HashMap<String, Vec<String>>,
    pub running_containers_by_profile: HashMap<String, Vec<Container>>,
    pub in_flight_popover_containers: HashSet<String>,

    active_action_tasks: HashMap<String, AbortHandle>,
    engine_cache: HashMap<String, Arc<dyn ContainerEngine>>,
    is_menu_bar_visible: bool,
    is_main_window_visible: bool,
    polling_task: Option<AbortHandle>,
}

impl ProfileStoreState {
    pub fn is_colima_missing(&self) -> bool {
        !self.binary_resolution.is_colima_available()
    }

    pub fn is_docker_missing(&self) -> bool {
        !self.binary_resolution.is_docker_available()
    }

    pub fn running_count(&self) -> usize {
        self.profiles.iter().filter(|p| p.is_running()).count()
    }

    pub fn has_active_actions(&self) -> bool {
        !self.in_flight_profiles.is_empty() || !self.in_flight_popover_containers.is_empty()
    }

    pub fn is_in_flight(&self, profile_name: &str) -> bool {
        self.in_flight_profiles.contains(profile_name)
    }

    pub fn is_popover_container_in_flight(&self, container_id: &str, profile_name: &str) -> bool {
        self.in_flight_popover_containers
            .contains(&popover_container_key(container_id, profile_name))
    }
}

/// Holds Colima profile state, Docker contexts, per-profile logs/status, and polling lifecycle.
pub struct ProfileStore {
    state: Arc<Mutex<ProfileStoreState>>,
    service: Arc<dyn ColimaServicing>,
    locator: Arc<dyn BinaryLocating>,
    runner: Arc<dyn CommandRunner>,
    applescript_runner: AppleScriptRunner,
    repaint: Option<RepaintCallback>,
    polling_interval: Duration,
}

impl ProfileStore {
    const MAX_OUTPUT_LINES: usize = 500;

    pub fn new(
        service: Arc<dyn ColimaServicing>,
        locator: Arc<dyn BinaryLocating>,
        runner: Arc<dyn CommandRunner>,
    ) -> Arc<Self> {
        let binary_resolution = locator.locate_all();
        Arc::new(Self {
            state: Arc::new(Mutex::new(ProfileStoreState {
                profiles: Vec::new(),
                docker_contexts: Vec::new(),
                binary_resolution,
                in_flight_profiles: HashSet::new(),
                creating_profiles: Vec::new(),
                is_loading: false,
                last_error: None,
                sidebar_selection: None,
                selected_profile_tab: ProfileTab::Overview,
                show_new_profile_sheet: false,
                config_drafts: HashMap::new(),
                status_by_profile: HashMap::new(),
                logs_by_profile: HashMap::new(),
                running_containers_by_profile: HashMap::new(),
                in_flight_popover_containers: HashSet::new(),
                active_action_tasks: HashMap::new(),
                engine_cache: HashMap::new(),
                is_menu_bar_visible: false,
                is_main_window_visible: false,
                polling_task: None,
            })),
            service,
            locator,
            runner,
            applescript_runner: Arc::new(|script| {
                TerminalLauncher::run_applescript(script).map_err(|e| e.to_string())
            }),
            repaint: None,
            polling_interval: Duration::from_secs(5),
        })
    }

    pub fn live(
        locator: Arc<dyn BinaryLocating>,
        repaint: Option<RepaintCallback>,
    ) -> Arc<Self> {
        let runner: Arc<dyn CommandRunner> = Arc::new(ProcessRunner::default());
        let service: Arc<dyn ColimaServicing> =
            Arc::new(ColimaService::live(runner.clone(), locator.clone()));
        let binary_resolution = locator.locate_all();
        Arc::new(Self {
            state: Arc::new(Mutex::new(ProfileStoreState {
                profiles: Vec::new(),
                docker_contexts: Vec::new(),
                binary_resolution,
                in_flight_profiles: HashSet::new(),
                creating_profiles: Vec::new(),
                is_loading: false,
                last_error: None,
                sidebar_selection: None,
                selected_profile_tab: ProfileTab::Overview,
                show_new_profile_sheet: false,
                config_drafts: HashMap::new(),
                status_by_profile: HashMap::new(),
                logs_by_profile: HashMap::new(),
                running_containers_by_profile: HashMap::new(),
                in_flight_popover_containers: HashSet::new(),
                active_action_tasks: HashMap::new(),
                engine_cache: HashMap::new(),
                is_menu_bar_visible: false,
                is_main_window_visible: false,
                polling_task: None,
            })),
            service,
            locator,
            runner,
            applescript_runner: Arc::new(|script| {
                TerminalLauncher::run_applescript(script).map_err(|e| e.to_string())
            }),
            repaint,
            polling_interval: Duration::from_secs(5),
        })
    }

    pub fn with_applescript_runner(mut self, runner: AppleScriptRunner) -> Self {
        self.applescript_runner = runner;
        self
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, ProfileStoreState> {
        self.state.lock().expect("profile store mutex poisoned")
    }

    fn notify_repaint(&self) {
        if let Some(cb) = &self.repaint {
            cb();
        }
    }

    pub fn recheck_binaries(&self) {
        let next = self.locator.locate_all();
        let mut st = self.state();
        if st.binary_resolution != next {
            st.binary_resolution = next;
        }
    }

    pub fn dismiss_error(&self) {
        self.state().last_error = None;
        self.notify_repaint();
    }

    pub fn clear_logs(&self, profile_name: &str) {
        self.state()
            .logs_by_profile
            .insert(profile_name.to_string(), Vec::new());
        self.notify_repaint();
    }

    pub fn config_file_path(&self, profile_name: &str) -> PathBuf {
        self.service.config_file_path(profile_name)
    }

    pub async fn read_config(&self, profile_name: &str) -> Result<String, String> {
        self.service.read_config(profile_name).await
    }

    pub async fn write_config(&self, contents: &str, profile_name: &str) -> Result<(), String> {
        self.service.write_config(contents, profile_name).await
    }

    pub fn open_shell(&self, profile_name: &str) {
        let colima_path = self
            .locator
            .locate(BinaryKind::Colima)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "colima".to_string());
        let script = ColimaService::shell_applescript(profile_name, &colima_path);
        if let Err(err) = (self.applescript_runner)(&script) {
            self.state().last_error = Some(err);
            self.notify_repaint();
        }
    }

    pub fn engine_for_profile(&self, profile: &ColimaProfile) -> Arc<dyn ContainerEngine> {
        let runtime = {
            let st = self.state();
            st.status_by_profile
                .get(&profile.name)
                .and_then(|s| s.runtime.as_deref())
                .or(profile.runtime.as_deref())
                .unwrap_or("docker")
                .trim()
                .to_ascii_lowercase()
        };
        let cache_key = format!("{}::{runtime}", profile.name);
        {
            let st = self.state();
            if let Some(cached) = st.engine_cache.get(&cache_key) {
                return cached.clone();
            }
        }
        let created: Arc<dyn ContainerEngine> = if runtime == "containerd" {
            Arc::new(CLIContainerEngine::nerdctl(
                &profile.name,
                self.runner.clone(),
                self.locator.clone(),
            ))
        } else {
            Arc::new(CLIContainerEngine::docker(
                profile.docker_context_name(),
                self.runner.clone(),
                self.locator.clone(),
            ))
        };
        self.state()
            .engine_cache
            .insert(cache_key, created.clone());
        created
    }

    pub fn engine_for_profile_name(&self, profile_name: &str) -> Arc<dyn ContainerEngine> {
        let maybe_profile = {
            let st = self.state();
            st.profiles.iter().find(|p| p.name == profile_name).cloned()
        };
        if let Some(profile) = maybe_profile {
            return self.engine_for_profile(&profile);
        }
        let context_name = ColimaService::docker_context_name(profile_name);
        Arc::new(CLIContainerEngine::docker(
            context_name,
            self.runner.clone(),
            self.locator.clone(),
        ))
    }

    pub async fn refresh(&self, silent: bool) {
        self.recheck_binaries();
        let (is_missing, docker_available) = {
            let mut st = self.state();
            if st.is_colima_missing() {
                st.profiles.clear();
                st.docker_contexts.clear();
                st.status_by_profile.clear();
                st.running_containers_by_profile.clear();
                (true, false)
            } else {
                if !silent {
                    st.is_loading = true;
                }
                (false, st.binary_resolution.is_docker_available())
            }
        };

        if is_missing {
            self.notify_repaint();
            return;
        }
        self.notify_repaint();

        let profiles_result = self.service.list_profiles().await;
        let contexts_result = if docker_available {
            self.service.list_docker_contexts().await.ok()
        } else {
            Some(Vec::new())
        };

        let should_refresh_popover = {
            let mut st = self.state();
            if !silent {
                st.is_loading = false;
            }
            match profiles_result {
                Ok(mut next_profiles) => {
                    for pending in &st.creating_profiles {
                        if !next_profiles.iter().any(|p| p.name == pending.name) {
                            next_profiles.push(pending.clone());
                        }
                    }
                    if st.profiles != next_profiles {
                        st.profiles = next_profiles;
                    }
                    let next_contexts = contexts_result.unwrap_or_default();
                    if st.docker_contexts != next_contexts {
                        st.docker_contexts = next_contexts;
                    }
                    Self::prune_inactive_profile_state_locked(&mut st);
                    st.is_menu_bar_visible
                }
                Err(err) => {
                    Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
                    false
                }
            }
        };

        self.notify_repaint();

        if should_refresh_popover {
            self.refresh_running_containers_for_popover().await;
        }
    }

    pub async fn load_status(&self, profile_name: &str) {
        let should_clear = {
            let st = self.state();
            st.profiles
                .iter()
                .find(|p| p.name == profile_name)
                .is_some_and(|p| !p.is_running())
        };
        if should_clear {
            self.state().status_by_profile.remove(profile_name);
            self.notify_repaint();
            return;
        }

        match self.service.status(profile_name).await {
            Ok(status) => {
                self.state()
                    .status_by_profile
                    .insert(profile_name.to_string(), status);
                self.notify_repaint();
            }
            Err(err) => {
                if matches!(
                    &err,
                    CommandError::BinaryNotFound { name, .. } if name == BinaryKind::Colima.as_str()
                ) {
                    let mut st = self.state();
                    Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
                    self.notify_repaint();
                } else {
                    tracing::debug!("Status lookup failed for {profile_name}: {err}");
                }
            }
        }
    }

    pub async fn start(self: &Arc<Self>, profile: &str) {
        let profile_owned = profile.to_string();
        self.run_profile_action(&profile_owned, move |store, prof| async move {
            store.append_log_line(&format!("$ colima start {prof}"), &prof);
            let mut stream = store.service.start(&prof);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(line) => store.append_log_line(&line, &prof),
                    Err(err) => return Err(err),
                }
            }
            Ok(())
        })
        .await;
    }

    /// Shows the profile `config` will create, selected on its Logs tab, before `colima list`
    /// knows it. Call it on the UI thread before spawning `create_and_start`; repeat calls are no-ops.
    pub fn begin_create(&self, config: &ProfileCreateConfig) {
        {
            let mut st = self.state();
            if !st.creating_profiles.iter().any(|p| p.name == config.name) {
                const GIB: i64 = 1024 * 1024 * 1024;
                let mut pending = ColimaProfile::new(config.name.clone(), ProfileStatus::Stopped);
                pending.arch = Some(config.arch.as_str().to_string());
                pending.cpus = i32::try_from(config.cpu).ok();
                pending.memory = i64::try_from(config.memory_gb).ok().map(|gb| gb * GIB);
                pending.disk = i64::try_from(config.disk_gb).ok().map(|gb| gb * GIB);
                pending.runtime = Some(config.runtime.as_str().to_string());
                if !st.profiles.iter().any(|p| p.name == pending.name) {
                    st.profiles.push(pending.clone());
                }
                st.creating_profiles.push(pending);
            }
            st.sidebar_selection = Some(SidebarSelection::Overview(config.name.clone()));
            st.selected_profile_tab = ProfileTab::Logs;
        }
        self.notify_repaint();
    }

    pub async fn create_and_start(self: &Arc<Self>, config: ProfileCreateConfig) {
        self.begin_create(&config);
        let profile_name = config.name.clone();
        let created_name = profile_name.clone();
        self.run_profile_action(&profile_name, move |store, prof| async move {
            store.append_log_line(&format!("$ {}", config.command_preview("colima")), &prof);
            let mut stream = store.service.create_and_start(&config);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(line) => store.append_log_line(&line, &prof),
                    Err(err) => return Err(err),
                }
            }
            Ok(())
        })
        .await;
        // Finished, failed or cancelled: from here on only `colima list` decides whether it exists.
        self.state().creating_profiles.retain(|p| p.name != created_name);
        self.refresh(true).await;
    }

    pub async fn stop(self: &Arc<Self>, profile: &str) {
        let profile_owned = profile.to_string();
        self.run_profile_action(&profile_owned, move |store, prof| async move {
            store.append_log_line(&format!("$ colima stop {prof}"), &prof);
            store.service.stop(&prof).await?;
            store.append_log_line(&format!("Stopped profile '{prof}'."), &prof);
            Ok(())
        })
        .await;
    }

    pub async fn restart(self: &Arc<Self>, profile: &str) {
        let profile_owned = profile.to_string();
        self.run_profile_action(&profile_owned, move |store, prof| async move {
            store.append_log_line(&format!("$ colima restart {prof}"), &prof);
            let mut stream = store.service.restart(&prof);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(line) => store.append_log_line(&line, &prof),
                    Err(err) => return Err(err),
                }
            }
            Ok(())
        })
        .await;
    }

    pub async fn delete(self: &Arc<Self>, profile: &str) {
        let profile_owned = profile.to_string();
        self.run_profile_action(&profile_owned, move |store, prof| async move {
            store.service.delete(&prof).await?;
            let mut st = store.state();
            st.status_by_profile.remove(&prof);
            st.logs_by_profile.remove(&prof);
            st.running_containers_by_profile.remove(&prof);
            st.config_drafts.remove(&prof);
            Ok(())
        })
        .await;
    }

    pub fn cancel_action(&self, profile_name: &str) {
        let handle = self.state().active_action_tasks.get(profile_name).cloned();
        if let Some(handle) = handle {
            self.append_log_line(
                &format!("Cancelling operation for '{profile_name}'…"),
                profile_name,
            );
            handle.abort();
        }
    }

    pub async fn select_docker_context(&self, name: &str) {
        match self.service.use_docker_context(name).await {
            Ok(()) => match self.service.list_docker_contexts().await {
                Ok(contexts) => {
                    self.state().docker_contexts = contexts;
                    self.notify_repaint();
                }
                Err(err) => {
                    let mut st = self.state();
                    Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
                    self.notify_repaint();
                }
            },
            Err(err) => {
                let mut st = self.state();
                Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
                self.notify_repaint();
            }
        }
    }

    pub fn set_menu_bar_visible(self: &Arc<Self>, visible: bool, rt: &tokio::runtime::Handle) {
        let changed = {
            let mut st = self.state();
            if st.is_menu_bar_visible == visible {
                false
            } else {
                st.is_menu_bar_visible = visible;
                true
            }
        };
        if changed {
            self.update_polling_state(rt);
            if visible {
                let store = Arc::clone(self);
                rt.spawn(async move {
                    store.refresh(false).await;
                });
            }
        }
    }

    pub fn set_main_window_visible(self: &Arc<Self>, visible: bool, rt: &tokio::runtime::Handle) {
        let changed = {
            let mut st = self.state();
            if st.is_main_window_visible == visible {
                false
            } else {
                st.is_main_window_visible = visible;
                true
            }
        };
        if changed {
            self.update_polling_state(rt);
            if visible {
                let store = Arc::clone(self);
                rt.spawn(async move {
                    store.refresh(false).await;
                });
            }
        }
    }

    pub async fn stop_popover_container(&self, container_id: &str, profile_name: &str) {
        let key = popover_container_key(container_id, profile_name);
        {
            let mut st = self.state();
            if !st.in_flight_popover_containers.insert(key.clone()) {
                return;
            }
        }
        self.notify_repaint();

        let engine = self.engine_for_profile_name(profile_name);
        let result = engine.stop_container(container_id).await;
        self.state().in_flight_popover_containers.remove(&key);

        match result {
            Ok(()) => {
                self.refresh_running_containers(profile_name).await;
            }
            Err(err) => {
                let mut st = self.state();
                Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
                self.notify_repaint();
            }
        }
    }

    async fn run_profile_action<F, Fut>(self: &Arc<Self>, profile: &str, operation: F)
    where
        F: FnOnce(Arc<Self>, String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<(), CommandError>> + Send + 'static,
    {
        {
            let mut st = self.state();
            if !st.in_flight_profiles.insert(profile.to_string()) {
                return;
            }
        }
        self.notify_repaint();

        let store = Arc::clone(self);
        let profile_owned = profile.to_string();
        let join_handle = tokio::spawn(async move { operation(store, profile_owned).await });

        self.state()
            .active_action_tasks
            .insert(profile.to_string(), join_handle.abort_handle());

        match join_handle.await {
            Ok(Ok(())) => {}
            Ok(Err(CommandError::Cancelled { .. })) => {
                self.append_log_line("Operation cancelled.", profile);
            }
            Ok(Err(err)) => {
                self.append_log_line(&format!("Error: {err}"), profile);
                let mut st = self.state();
                Self::handle_command_error_locked(&mut st, &err, self.locator.as_ref());
            }
            Err(join_err) if join_err.is_cancelled() => {
                self.append_log_line("Operation cancelled.", profile);
            }
            Err(join_err) => {
                self.append_log_line(&format!("Error: {join_err}"), profile);
                self.state().last_error = Some(join_err.to_string());
            }
        }

        {
            let mut st = self.state();
            st.in_flight_profiles.remove(profile);
            st.active_action_tasks.remove(profile);
        }

        self.refresh(false).await;
        let is_running = {
            let st = self.state();
            st.profiles
                .iter()
                .find(|p| p.name == profile)
                .is_some_and(ColimaProfile::is_running)
        };
        if is_running {
            self.load_status(profile).await;
        }
        self.notify_repaint();
    }

    fn append_log_line(&self, line: &str, profile: &str) {
        {
            let mut st = self.state();
            let lines = st
                .logs_by_profile
                .entry(profile.to_string())
                .or_default();
            lines.push(line.to_string());
            if lines.len() > Self::MAX_OUTPUT_LINES {
                let excess = lines.len() - Self::MAX_OUTPUT_LINES;
                lines.drain(0..excess);
            }
        }
        self.notify_repaint();
    }

    fn handle_command_error_locked(
        st: &mut ProfileStoreState,
        error: &CommandError,
        locator: &dyn BinaryLocating,
    ) {
        if matches!(
            error,
            CommandError::BinaryNotFound { name, .. } if name == BinaryKind::Colima.as_str()
        ) {
            st.binary_resolution = locator.locate_all();
            st.profiles.clear();
            st.docker_contexts.clear();
            st.status_by_profile.clear();
            st.running_containers_by_profile.clear();
        }
        st.last_error = Some(error.to_string());
    }

    fn update_polling_state(self: &Arc<Self>, rt: &tokio::runtime::Handle) {
        let mut st = self.state();
        let should_poll = st.is_menu_bar_visible || st.is_main_window_visible;
        if should_poll {
            if st.polling_task.is_some() {
                return;
            }
            let store = Arc::clone(self);
            let interval = self.polling_interval;
            let handle = rt.spawn(async move {
                loop {
                    tokio::time::sleep(interval).await;
                    let still_visible = {
                        let s = store.state();
                        s.is_menu_bar_visible || s.is_main_window_visible
                    };
                    if !still_visible {
                        break;
                    }
                    store.refresh(true).await;
                }
            });
            st.polling_task = Some(handle.abort_handle());
        } else if let Some(handle) = st.polling_task.take() {
            handle.abort();
        }
    }

    fn prune_inactive_profile_state_locked(st: &mut ProfileStoreState) {
        let running_names: HashSet<String> = st
            .profiles
            .iter()
            .filter(|p| p.is_running())
            .map(|p| p.name.clone())
            .collect();
        st.status_by_profile
            .retain(|name, _| running_names.contains(name));
        st.running_containers_by_profile
            .retain(|name, _| running_names.contains(name));
    }

    async fn refresh_running_containers_for_popover(&self) {
        let running_profiles: Vec<ColimaProfile> = {
            let st = self.state();
            st.profiles
                .iter()
                .filter(|p| p.is_running())
                .cloned()
                .collect()
        };
        for profile in running_profiles {
            self.refresh_running_containers(&profile.name).await;
        }
    }

    async fn refresh_running_containers(&self, profile_name: &str) {
        let engine = self.engine_for_profile_name(profile_name);
        match engine.list_containers().await {
            Ok(containers) => {
                let running: Vec<Container> =
                    containers.into_iter().filter(Container::is_running).collect();
                self.state()
                    .running_containers_by_profile
                    .insert(profile_name.to_string(), running);
                self.notify_repaint();
            }
            Err(err) => {
                tracing::debug!("Popover container refresh failed for {profile_name}: {err}");
            }
        }
    }
}

fn popover_container_key(container_id: &str, profile_name: &str) -> String {
    format!("{profile_name}::{container_id}")
}
