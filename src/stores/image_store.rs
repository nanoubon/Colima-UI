use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::AbortHandle;
use uuid::Uuid;

use crate::core::error::CommandError;
use crate::core::format::{ByteSizeParser, format_bytes_decimal};
use crate::models::container::RunContainerConfig;
use crate::models::image::{
    DockerImage, DockerVolume, ImageHistoryLayer, ImageInspectInfo, ImageTagValidator,
    PullProgress, SystemDiskUsage,
};
use crate::services::container_engine::{ContainerEngine, ContainerEngineCapabilities};
use crate::stores::profile_store::RepaintCallback;

/// Usage filter shared by the Local images and Volumes lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UsageFilter {
    #[default]
    All,
    InUse,
    Unused,
}

impl UsageFilter {
    pub const ALL: [UsageFilter; 3] = [Self::All, Self::InUse, Self::Unused];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::InUse => "In use",
            Self::Unused => "Unused",
        }
    }

    pub const fn matches(self, in_use: bool) -> bool {
        match self {
            Self::All => true,
            Self::InUse => in_use,
            Self::Unused => !in_use,
        }
    }
}

pub type ActiveImagesProvider = Arc<dyn Fn() -> HashSet<String> + Send + Sync>;

pub struct ImageStoreState {
    pub images: Vec<DockerImage>,
    pub disk_usage: Vec<SystemDiskUsage>,
    pub volumes: Vec<DockerVolume>,
    pub in_flight_ids: HashSet<String>,
    pub search_text: String,
    pub image_filter: UsageFilter,
    pub volume_search_text: String,
    pub volume_filter: UsageFilter,
    /// Selected image rows, keyed by `DockerImage::removal_reference()`.
    pub selected_image_refs: HashSet<String>,
    pub selected_volume_names: HashSet<String>,
    pub pull_reference: String,
    pub pull_progress: Option<PullProgress>,
    pub is_pulling: bool,
    pub inspected_image_id: Option<String>,
    pub inspect_info: Option<ImageInspectInfo>,
    pub history_layers: Vec<ImageHistoryLayer>,
    pub is_loading: bool,
    pub has_loaded_once: bool,
    pub last_error: Option<String>,
    pub last_prune_notice: Option<String>,
    pub capabilities: ContainerEngineCapabilities,
    pub active_profile_name: Option<String>,

    config_generation: u64,
    engine: Option<Arc<dyn ContainerEngine>>,
    pull_task: Option<AbortHandle>,
    active_pull_id: Option<Uuid>,
    polling_task: Option<AbortHandle>,
    active_images_provider: Option<ActiveImagesProvider>,
    last_synced_active_images: HashSet<String>,
}

impl ImageStoreState {
    pub fn filtered_images(&self) -> Vec<DockerImage> {
        let query = self.search_text.trim().to_ascii_lowercase();
        self.images
            .iter()
            .filter(|image| {
                self.image_filter.matches(image.in_use)
                    && (query.is_empty() || Self::image_matches(image, &query))
            })
            .cloned()
            .collect()
    }

    /// Removal references of visible images that no action is running on, in list order.
    pub fn selectable_image_refs(&self) -> Vec<String> {
        self.filtered_images()
            .iter()
            .filter(|i| !ImageStore::is_image_in_flight(&self.in_flight_ids, i))
            .map(|i| i.removal_reference())
            .collect()
    }

    /// Names of visible volumes that no action is running on, in list order.
    pub fn selectable_volume_names(&self) -> Vec<String> {
        self.filtered_volumes()
            .into_iter()
            .map(|v| v.name)
            .filter(|n| !self.in_flight_ids.contains(&ImageStore::volume_in_flight_key(n)))
            .collect()
    }

    /// Selected images that a bulk remove would act on: visible and not already busy.
    pub fn visible_selected_image_refs(&self) -> HashSet<String> {
        self.selectable_image_refs()
            .into_iter()
            .filter(|r| self.selected_image_refs.contains(r))
            .collect()
    }

    /// Selected volumes that a bulk remove would act on: visible and not already busy.
    pub fn visible_selected_volume_names(&self) -> HashSet<String> {
        self.selectable_volume_names()
            .into_iter()
            .filter(|n| self.selected_volume_names.contains(n))
            .collect()
    }

    pub fn filtered_volumes(&self) -> Vec<DockerVolume> {
        let query = self.volume_search_text.trim().to_ascii_lowercase();
        // Engines without volume in-use info report `false` for all volumes, so the usage filter is ignored.
        let usage = if self.capabilities.supports_volume_in_use {
            self.volume_filter
        } else {
            UsageFilter::All
        };
        self.volumes
            .iter()
            .filter(|vol| {
                usage.matches(vol.in_use)
                    && (query.is_empty()
                        || vol.name.to_ascii_lowercase().contains(&query)
                        || vol.driver.to_ascii_lowercase().contains(&query))
            })
            .cloned()
            .collect()
    }

    fn image_matches(image: &DockerImage, query: &str) -> bool {
        image.repository.to_ascii_lowercase().contains(query)
            || image.tag.to_ascii_lowercase().contains(query)
            || image.short_id().to_ascii_lowercase().contains(query)
            || image.id.to_ascii_lowercase().contains(query)
            || image
                .display_reference()
                .to_ascii_lowercase()
                .contains(query)
    }

    pub fn has_active_actions(&self) -> bool {
        !self.in_flight_ids.is_empty() || self.is_pulling
    }

    pub fn total_disk_summary(&self) -> String {
        if !self.capabilities.supports_system_df || self.disk_usage.is_empty() {
            return String::new();
        }

        let total_bytes: i64 = self
            .disk_usage
            .iter()
            .map(|row| ByteSizeParser::parse_bytes(&row.size).unwrap_or(0))
            .sum();

        let formatted_total = if total_bytes > 0 {
            Some(format_bytes_decimal(total_bytes))
        } else {
            None
        };

        if let Some(images_row) = self
            .disk_usage
            .iter()
            .find(|r| r.usage_type.eq_ignore_ascii_case("Images"))
        {
            let images_part = if images_row.reclaimable.trim().is_empty() {
                format!("Images: {}", images_row.size)
            } else {
                format!(
                    "Images: {} ({} reclaimable)",
                    images_row.size, images_row.reclaimable
                )
            };
            if let Some(total) = formatted_total {
                return format!("Total: {total} · {images_part}");
            }
            return images_part;
        }

        if let Some(total) = formatted_total {
            return format!("Total: {total}");
        }

        self.disk_usage
            .iter()
            .map(|r| format!("{}: {}", r.usage_type, r.size))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn is_in_flight(&self, id: &str) -> bool {
        self.in_flight_ids.contains(id)
    }
}

/// Holds container image inventory, pull progress, inspection/history metadata, disk usage, and locks.
pub struct ImageStore {
    state: Arc<Mutex<ImageStoreState>>,
    polling_interval: Duration,
    repaint: Option<RepaintCallback>,
}

impl ImageStore {
    const PRUNE_IN_FLIGHT_KEY: &'static str = "__prune_images__";
    const PRUNE_VOLUMES_IN_FLIGHT_KEY: &'static str = "__prune_volumes__";
    const RUN_IN_FLIGHT_PREFIX: &'static str = "__run_image__";

    pub fn new(polling_interval: Duration, repaint: Option<RepaintCallback>) -> Arc<Self> {
        Arc::new(Self {
            state: Arc::new(Mutex::new(ImageStoreState {
                images: Vec::new(),
                disk_usage: Vec::new(),
                volumes: Vec::new(),
                in_flight_ids: HashSet::new(),
                search_text: String::new(),
                image_filter: UsageFilter::All,
                volume_search_text: String::new(),
                volume_filter: UsageFilter::All,
                selected_image_refs: HashSet::new(),
                selected_volume_names: HashSet::new(),
                pull_reference: String::new(),
                pull_progress: None,
                is_pulling: false,
                inspected_image_id: None,
                inspect_info: None,
                history_layers: Vec::new(),
                is_loading: false,
                has_loaded_once: false,
                last_error: None,
                last_prune_notice: None,
                capabilities: ContainerEngineCapabilities::docker(),
                active_profile_name: None,
                config_generation: 0,
                engine: None,
                pull_task: None,
                active_pull_id: None,
                polling_task: None,
                active_images_provider: None,
                last_synced_active_images: HashSet::new(),
            })),
            polling_interval,
            repaint,
        })
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, ImageStoreState> {
        self.state.lock().expect("image store mutex poisoned")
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

    pub fn volume_in_flight_key(name: &str) -> String {
        format!("volume:{name}")
    }

    /// Image actions lock on the removal reference, which is either the ID or the display reference.
    pub fn is_image_in_flight(in_flight_ids: &HashSet<String>, image: &DockerImage) -> bool {
        in_flight_ids.contains(&image.id) || in_flight_ids.contains(&image.display_reference())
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

        st.capabilities = engine
            .as_ref()
            .map(|e| e.capabilities())
            .unwrap_or_else(ContainerEngineCapabilities::docker);
        st.engine = engine;

        if same_profile && same_engine_presence && same_context && same_caps {
            return;
        }

        st.active_profile_name = normalized;
        st.config_generation += 1;
        st.has_loaded_once = false;
        if let Some(handle) = st.pull_task.take() {
            handle.abort();
        }
        st.active_pull_id = None;
        st.is_pulling = false;
        st.pull_progress = None;
        st.images.clear();
        st.disk_usage.clear();
        st.volumes.clear();
        st.selected_image_refs.clear();
        st.selected_volume_names.clear();
        st.inspected_image_id = None;
        st.inspect_info = None;
        st.history_layers.clear();
        st.last_error = None;
        st.last_prune_notice = None;
        st.last_synced_active_images.clear();
        drop(st);
        self.notify_repaint();
    }

    pub async fn refresh(&self, active_container_images: HashSet<String>, silent: bool) {
        let (engine, should_show_loading, generation_at_start) = {
            let mut st = self.state();
            st.last_synced_active_images = active_container_images.clone();
            let Some(engine) = st.engine.clone() else {
                st.images.clear();
                st.disk_usage.clear();
                st.volumes.clear();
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

        let (images_res, volumes_res) = tokio::join!(engine.list_images(), engine.list_volumes());

        let df_res = if should_show_loading
            && images_res.is_ok()
            && volumes_res.is_ok()
            && engine.capabilities().supports_system_df
        {
            Some(engine.system_disk_usage().await.unwrap_or_default())
        } else if should_show_loading {
            Some(Vec::new())
        } else {
            None
        };

        {
            let mut st = self.state();
            if st.config_generation != generation_at_start {
                return;
            }
            if should_show_loading {
                st.is_loading = false;
            }
            match (images_res, volumes_res) {
                (Ok(fetched_images), Ok(fetched_volumes)) => {
                    if st.volumes != fetched_volumes {
                        st.volumes = fetched_volumes;
                    }
                    let next_images =
                        Self::applying_in_use(fetched_images, &active_container_images);
                    if st.images != next_images {
                        st.images = next_images;
                    }
                    if let Some(next_df) = df_res
                        && st.disk_usage != next_df
                    {
                        st.disk_usage = next_df;
                    }
                    let image_refs: HashSet<String> =
                        st.images.iter().map(|i| i.removal_reference()).collect();
                    st.selected_image_refs.retain(|r| image_refs.contains(r));
                    let volume_names: HashSet<String> =
                        st.volumes.iter().map(|v| v.name.clone()).collect();
                    st.selected_volume_names.retain(|n| volume_names.contains(n));
                    st.has_loaded_once = true;
                }
                (Err(CommandError::Cancelled { .. }), _)
                | (_, Err(CommandError::Cancelled { .. })) => return,
                (Err(err), _) | (_, Err(err)) => {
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

    pub fn sync_in_use(&self, active_container_images: HashSet<String>) {
        let mut st = self.state();
        st.last_synced_active_images = active_container_images.clone();
        let current = st.images.clone();
        let updated = Self::applying_in_use(current, &active_container_images);
        if st.images != updated {
            st.images = updated;
        }
        drop(st);
        self.notify_repaint();
    }

    pub fn start_pull(self: &Arc<Self>, reference: Option<&str>, rt: &tokio::runtime::Handle) {
        let pull_id = Uuid::new_v4();
        let (target_ref, engine) = {
            let mut st = self.state();
            if st.is_pulling {
                return;
            }
            let Some(engine) = st.engine.clone() else {
                return;
            };
            let raw_ref = reference.unwrap_or(&st.pull_reference).trim().to_string();
            if raw_ref.is_empty() {
                return;
            }
            if let Some(r) = reference {
                st.pull_reference = r.to_string();
            }
            st.active_pull_id = Some(pull_id);
            st.is_pulling = true;
            st.pull_progress = Some(PullProgress::default());
            st.last_error = None;
            (raw_ref, engine)
        };
        self.notify_repaint();

        let store = Arc::clone(self);
        let handle = rt.spawn(async move {
            let mut progress = PullProgress::default();
            let mut stream = engine.pull_image(&target_ref);
            let mut failed_err = None;

            while let Some(item) = stream.next().await {
                match item {
                    Ok(line) => {
                        progress.ingest(&line);
                        let mut st = store.state();
                        if st.active_pull_id != Some(pull_id) {
                            return;
                        }
                        st.pull_progress = Some(progress.clone());
                        drop(st);
                        store.notify_repaint();
                    }
                    Err(err) => {
                        failed_err = Some(err);
                        break;
                    }
                }
            }

            let active_refs = {
                let mut st = store.state();
                if st.active_pull_id != Some(pull_id) {
                    return;
                }
                st.is_pulling = false;
                st.pull_task = None;
                st.active_pull_id = None;
                if let Some(err) = failed_err {
                    if !matches!(err, CommandError::Cancelled { .. }) {
                        st.last_error = Some(err.to_string());
                    }
                    drop(st);
                    store.notify_repaint();
                    return;
                }
                if let Some(provider) = &st.active_images_provider {
                    provider()
                } else {
                    st.last_synced_active_images.clone()
                }
            };

            store.refresh(active_refs, false).await;
        });

        self.state().pull_task = Some(handle.abort_handle());
    }

    pub fn cancel_pull(&self) {
        {
            let mut st = self.state();
            if let Some(handle) = st.pull_task.take() {
                handle.abort();
            }
            st.active_pull_id = None;
            st.is_pulling = false;
            st.pull_progress = None;
        }
        self.notify_repaint();
    }

    pub async fn remove(&self, reference: &str, force: bool) {
        let ref_owned = reference.to_string();
        self.run_image_action(reference, |engine| async move {
            engine.remove_image(&ref_owned, force).await
        })
        .await;

        let mut st = self.state();
        if let Some(ref inspected) = st.inspected_image_id
            && !st.images.iter().any(|img| &img.id == inspected)
        {
            st.inspected_image_id = None;
            st.inspect_info = None;
            st.history_layers.clear();
        }
        drop(st);
        self.notify_repaint();
    }

    /// Tags `source` as `target`. Returns whether the tag command succeeded.
    pub async fn tag(&self, source: &str, target: &str) -> bool {
        let trimmed_target = target.trim().to_string();
        if !ImageTagValidator::is_valid(&trimmed_target) {
            self.state().last_error = Some(format!("Invalid image tag reference '{target}'."));
            self.notify_repaint();
            return false;
        }
        let source_owned = source.to_string();
        self.run_image_action(source, |engine| async move {
            engine.tag_image(&source_owned, &trimmed_target).await
        })
        .await
    }

    pub async fn load_inspect_and_history(&self, id: &str) {
        let engine = {
            let mut st = self.state();
            st.inspected_image_id = Some(id.to_string());
            st.inspect_info = None;
            st.history_layers.clear();
            match st.engine.clone() {
                Some(e) => e,
                None => return,
            }
        };
        self.notify_repaint();

        let (inspect_res, history_res) =
            tokio::join!(engine.inspect_image(id), engine.image_history(id));

        {
            let mut st = self.state();
            match (inspect_res, history_res) {
                (Ok(inspect), Ok(history)) => {
                    if st.inspected_image_id.as_deref() == Some(id) {
                        st.inspect_info = Some(inspect);
                        st.history_layers = history;
                    }
                }
                (Err(CommandError::Cancelled { .. }), _)
                | (_, Err(CommandError::Cancelled { .. })) => return,
                (Err(err), _) | (_, Err(err)) => {
                    st.last_error = Some(err.to_string());
                }
            }
        }
        self.notify_repaint();
    }

    pub async fn prune_dangling(&self) {
        self.prune(
            Self::PRUNE_IN_FLIGHT_KEY,
            "Pruned dangling images.",
            |engine| async move { engine.prune_images(false).await },
        )
        .await;
    }

    pub async fn prune_unused(&self) {
        self.prune(
            Self::PRUNE_IN_FLIGHT_KEY,
            "Pruned all unused images.",
            |engine| async move { engine.prune_images(true).await },
        )
        .await;
    }

    pub async fn remove_volume(&self, name: &str) {
        let key = Self::volume_in_flight_key(name);
        let name_owned = name.to_string();
        self.run_image_action(&key, |engine| async move {
            engine.remove_volume(&name_owned).await
        })
        .await;
    }

    /// Removes every selected, currently visible image without `-f`. Images that cannot be removed (e.g. used by a
    /// container) stay selected and are reported together in `last_error`.
    pub async fn remove_selected_images(&self) {
        let refs: Vec<String> = {
            let st = self.state();
            let visible = st.visible_selected_image_refs();
            st.images
                .iter()
                .map(|i| i.removal_reference())
                .filter(|r| visible.contains(r))
                .collect()
        };
        let removed = self
            .run_batch_remove(refs.clone(), refs, "image", |engine, reference| async move {
                engine.remove_image(&reference, false).await
            })
            .await;
        self.state()
            .selected_image_refs
            .retain(|r| !removed.contains(r));
    }

    /// Removes every selected, currently visible volume. Volumes that cannot be removed (e.g. in use) stay selected
    /// and are reported together in `last_error`.
    pub async fn remove_selected_volumes(&self) {
        let names: Vec<String> = {
            let st = self.state();
            let visible = st.visible_selected_volume_names();
            st.volumes
                .iter()
                .map(|v| v.name.clone())
                .filter(|n| visible.contains(n))
                .collect()
        };
        let keys: Vec<String> = names.iter().map(|n| Self::volume_in_flight_key(n)).collect();
        let removed = self
            .run_batch_remove(names, keys, "volume", |engine, name| async move {
                engine.remove_volume(&name).await
            })
            .await;
        self.state()
            .selected_volume_names
            .retain(|n| !removed.contains(n));
    }

    pub async fn prune_volumes(&self) {
        self.prune(
            Self::PRUNE_VOLUMES_IN_FLIGHT_KEY,
            "Pruned unused volumes.",
            |engine| async move { engine.prune_volumes().await },
        )
        .await;
    }

    pub async fn run_container(&self, config: &RunContainerConfig) -> bool {
        let validation_errors = config.validate();
        if !validation_errors.is_empty() {
            self.state().last_error = Some(validation_errors.join("\n"));
            self.notify_repaint();
            return false;
        }
        let lock_key = format!("{}{}", Self::RUN_IN_FLIGHT_PREFIX, config.image);
        let engine = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return false;
            };
            if !st.in_flight_ids.insert(lock_key.clone()) {
                return false;
            }
            engine
        };
        self.notify_repaint();

        let result = engine.run_container(config).await;
        let mut st = self.state();
        st.in_flight_ids.remove(&lock_key);
        let succeeded = match result {
            Ok(_) => true,
            Err(CommandError::Cancelled { .. }) => false,
            Err(err) => {
                st.last_error = Some(err.to_string());
                false
            }
        };
        drop(st);
        self.notify_repaint();
        succeeded
    }

    pub fn start_polling(
        self: &Arc<Self>,
        active_images_provider: ActiveImagesProvider,
        rt: &tokio::runtime::Handle,
    ) {
        {
            let mut st = self.state();
            st.active_images_provider = Some(active_images_provider);
            if st.polling_task.is_some() {
                return;
            }
        }
        let store = Arc::clone(self);
        let interval = self.polling_interval;
        let handle = rt.spawn(async move {
            loop {
                let (active_refs, silent) = {
                    let st = store.state();
                    let refs = match &st.active_images_provider {
                        Some(p) => p(),
                        None => st.last_synced_active_images.clone(),
                    };
                    (refs, st.has_loaded_once)
                };
                store.refresh(active_refs, silent).await;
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

    /// Runs `operation` on `id` and refreshes. Returns whether the operation itself succeeded.
    async fn run_image_action<F, Fut>(&self, id: &str, operation: F) -> bool
    where
        F: FnOnce(Arc<dyn ContainerEngine>) -> Fut,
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

        let result = operation(engine).await;
        let succeeded = result.is_ok();
        let active_refs = {
            let mut st = self.state();
            st.in_flight_ids.remove(id);
            match result {
                Ok(()) => {}
                Err(CommandError::Cancelled { .. }) => return false,
                Err(err) => {
                    st.last_error = Some(err.to_string());
                }
            }
            if let Some(provider) = &st.active_images_provider {
                provider()
            } else {
                st.last_synced_active_images.clone()
            }
        };
        self.refresh(active_refs, false).await;
        succeeded
    }

    /// Runs `operation` sequentially for each item (skipping items already in flight), then
    /// refreshes once. Reports "Removed X of N" in `last_prune_notice` and returns the items
    /// that were removed successfully.
    async fn run_batch_remove<F, Fut>(
        &self,
        items: Vec<String>,
        keys: Vec<String>,
        noun: &str,
        operation: F,
    ) -> HashSet<String>
    where
        F: Fn(Arc<dyn ContainerEngine>, String) -> Fut,
        Fut: std::future::Future<Output = Result<(), CommandError>>,
    {
        let mut succeeded = HashSet::new();
        let total = items.len();
        let (engine, eligible) = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return succeeded;
            };
            // Cleared so the same notice text shows again after a repeat run.
            st.last_prune_notice = None;
            let mut eligible = Vec::new();
            for (item, key) in items.into_iter().zip(keys) {
                if st.in_flight_ids.insert(key.clone()) {
                    eligible.push((item, key));
                }
            }
            if eligible.is_empty() {
                return succeeded;
            }
            (engine, eligible)
        };
        self.notify_repaint();

        let mut errors = Vec::new();
        for (item, _) in &eligible {
            match operation(engine.clone(), item.clone()).await {
                Ok(()) => {
                    succeeded.insert(item.clone());
                }
                Err(CommandError::Cancelled { .. }) => {}
                Err(err) => errors.push(format!("{item}: {err}")),
            }
        }

        let active_refs = {
            let mut st = self.state();
            for (_, key) in &eligible {
                st.in_flight_ids.remove(key);
            }
            if !errors.is_empty() {
                st.last_error = Some(errors.join("\n"));
            }
            if !succeeded.is_empty() {
                st.last_prune_notice =
                    Some(format!("Removed {} of {total} {noun}(s).", succeeded.len()));
            }
            if let Some(provider) = &st.active_images_provider {
                provider()
            } else {
                st.last_synced_active_images.clone()
            }
        };
        self.refresh(active_refs, false).await;
        succeeded
    }

    async fn prune<F, Fut>(&self, key: &str, default_notice: &str, operation: F)
    where
        F: FnOnce(Arc<dyn ContainerEngine>) -> Fut,
        Fut: std::future::Future<Output = Result<String, CommandError>>,
    {
        let engine = {
            let mut st = self.state();
            let Some(engine) = st.engine.clone() else {
                return;
            };
            if !st.in_flight_ids.insert(key.to_string()) {
                return;
            }
            engine
        };
        self.notify_repaint();

        let result = operation(engine).await;
        let active_refs = {
            let mut st = self.state();
            st.in_flight_ids.remove(key);
            match result {
                Ok(notice) => {
                    st.last_prune_notice = Some(if notice.is_empty() {
                        default_notice.to_string()
                    } else {
                        notice
                    });
                }
                Err(CommandError::Cancelled { .. }) => return,
                Err(err) => {
                    st.last_error = Some(err.to_string());
                }
            }
            if let Some(provider) = &st.active_images_provider {
                provider()
            } else {
                st.last_synced_active_images.clone()
            }
        };
        self.refresh(active_refs, false).await;
    }

    fn applying_in_use(
        images: Vec<DockerImage>,
        active_container_images: &HashSet<String>,
    ) -> Vec<DockerImage> {
        let normalized_refs: Vec<String> = active_container_images
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        images
            .into_iter()
            .map(|mut image| {
                image.in_use = Self::is_image_referenced(&image, &normalized_refs);
                image
            })
            .collect()
    }

    fn is_image_referenced(image: &DockerImage, active_refs: &[String]) -> bool {
        if active_refs.is_empty() {
            return false;
        }

        let image_full_id = Self::strip_sha256_prefix(&image.id).to_ascii_lowercase();
        let image_short_id = image.short_id().to_ascii_lowercase();
        let image_repo_tag =
            Self::normalize_reference(&format!("{}:{}", image.repository, image.tag));
        let display_ref = image.display_reference();

        for raw_ref in active_refs {
            if raw_ref == &image.id || raw_ref == &image.short_id() || raw_ref == &display_ref {
                return true;
            }

            let stripped_ref = Self::strip_sha256_prefix(raw_ref).to_ascii_lowercase();
            if !stripped_ref.is_empty()
                && stripped_ref.len() >= 6
                && (image_full_id.starts_with(&stripped_ref) || stripped_ref == image_short_id)
            {
                return true;
            }

            if !image.is_dangling() {
                let normalized_ref = Self::normalize_reference(raw_ref);
                if normalized_ref == image_repo_tag {
                    return true;
                }
            }
        }

        false
    }

    fn strip_sha256_prefix(value: &str) -> &str {
        value.strip_prefix("sha256:").unwrap_or(value)
    }

    fn normalize_reference(reference: &str) -> String {
        let mut r = reference.trim().to_string();
        if let Some(rest) = r.strip_prefix("docker.io/library/") {
            r = rest.to_string();
        } else if let Some(rest) = r.strip_prefix("docker.io/") {
            r = rest.to_string();
        }

        let search_start = match r.rfind('/') {
            Some(idx) => idx + 1,
            None => 0,
        };
        if !r[search_start..].contains(':') {
            r.push_str(":latest");
        }
        r
    }
}
