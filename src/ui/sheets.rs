use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use egui::{
    Align, ComboBox, DragValue, Layout, RichText, ScrollArea, TextEdit, Ui, Window,
};

use crate::core::settings::{AppSettings, AppearanceMode};
use crate::core::theme::ColimaPalette;
use crate::models::container::{
    ContainerEnvVar, EnvVarEntry, PortMappingEntry, RestartPolicy, RunContainerConfig,
    VolumeMountEntry,
};
use crate::models::image::DockerImage;
use crate::models::profile_create::{
    ContainerRuntime, HostCapabilities, ProfileCreateConfig, ProfileValidationError,
    VMArchitecture, VMType,
};
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::{
    brand_mark, colima_card, command_preview_box, destructive_button, meta_chip, notice_banner,
    primary_button, secondary_button, segmented_control, NoticeKind,
};

#[derive(Clone)]
pub enum DestructiveActionKind {
    DeleteProfile(String),
    KillContainer { id: String },
    RemoveContainer { id: String, force: bool },
    RemoveContainerGroup(crate::stores::container_store::ContainerGroup),
    BulkRemoveSelectedContainers,
    PruneContainers,
    RemoveImage { reference: String, force: bool },
    PruneDanglingImages,
    PruneAllUnusedImages,
    RemoveVolume(String),
    PruneVolumes,
}

#[derive(Clone)]
pub struct DestructiveConfirmation {
    pub title: String,
    pub message: String,
    pub required_text: Option<String>,
    pub confirm_label: String,
    pub action: DestructiveActionKind,
    pub typed_text: String,
}

impl DestructiveConfirmation {
    pub fn standard(
        title: impl Into<String>,
        message: impl Into<String>,
        confirm_label: impl Into<String>,
        action: DestructiveActionKind,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            required_text: None,
            confirm_label: confirm_label.into(),
            action,
            typed_text: String::new(),
        }
    }

    pub fn strong(
        title: impl Into<String>,
        message: impl Into<String>,
        required_text: impl Into<String>,
        confirm_label: impl Into<String>,
        action: DestructiveActionKind,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            required_text: Some(required_text.into()),
            confirm_label: confirm_label.into(),
            action,
            typed_text: String::new(),
        }
    }

    pub fn can_confirm(&self) -> bool {
        match &self.required_text {
            Some(required) => &self.typed_text == required,
            None => true,
        }
    }
}

#[derive(Default)]
pub struct NewProfileSheetState {
    pub config: ProfileCreateConfig,
    pub has_edited_name: bool,
    pub attempted_submit: bool,
}

pub struct RunContainerSheetState {
    pub config: RunContainerConfig,
    pub context_name: Option<String>,
    pub is_submitting: bool,
}

pub struct TagImageSheetState {
    pub image: DockerImage,
    pub target_reference: String,
    pub is_submitting: bool,
}

pub struct ImageInspectSheetState {
    pub image: DockerImage,
    pub revealed_env_indices: HashSet<usize>,
}

pub enum ActiveModal {
    NewProfile(NewProfileSheetState),
    RunContainer(RunContainerSheetState),
    TagImage(TagImageSheetState),
    ImageInspect(ImageInspectSheetState),
    ConfirmDestructive(DestructiveConfirmation),
    Settings,
    QuitGuard,
}

#[allow(clippy::too_many_arguments)]
pub fn render_active_modal(
    ctx: &egui::Context,
    palette: &ColimaPalette,
    modal: &mut Option<ActiveModal>,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    settings: &Arc<Mutex<AppSettings>>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
    confirm_quit: &mut bool,
) {
    let mut close_modal = false;

    match modal {
        Some(ActiveModal::NewProfile(state)) => {
            Window::new("New Colima Profile")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(580.0, 620.0))
                .show(ctx, |ui| {
                    close_modal = render_new_profile_sheet(ui, palette, state, profile_store, host, rt);
                });
        }
        Some(ActiveModal::RunContainer(state)) => {
            Window::new("Run Container")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(600.0, 620.0))
                .show(ctx, |ui| {
                    close_modal =
                        render_run_container_sheet(ui, palette, state, image_store, container_store, rt);
                });
        }
        Some(ActiveModal::TagImage(state)) => {
            Window::new("Tag Image")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(480.0, 290.0))
                .show(ctx, |ui| {
                    close_modal = render_tag_image_sheet(ui, palette, state, image_store, rt);
                });
        }
        Some(ActiveModal::ImageInspect(state)) => {
            Window::new("Inspect & Layer History")
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .default_size(egui::vec2(620.0, 560.0))
                .show(ctx, |ui| {
                    close_modal = render_image_inspect_sheet(ui, palette, state, image_store);
                });
        }
        Some(ActiveModal::ConfirmDestructive(conf)) => {
            let mut confirmed = false;
            Window::new(&conf.title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(450.0, 240.0))
                .show(ctx, |ui| {
                    let (close, do_confirm) = render_confirm_destructive_sheet(ui, palette, conf);
                    close_modal = close;
                    confirmed = do_confirm;
                });
            if confirmed {
                execute_destructive_action(
                    conf.action.clone(),
                    profile_store,
                    container_store,
                    image_store,
                    rt,
                );
                close_modal = true;
            }
        }
        Some(ActiveModal::Settings) => {
            Window::new("Settings")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(510.0, 440.0))
                .show(ctx, |ui| {
                    close_modal = render_settings_sheet(ui, palette, profile_store, settings, rt);
                });
        }
        Some(ActiveModal::QuitGuard) => {
            Window::new("Operations Still Running")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .fixed_size(egui::vec2(450.0, 190.0))
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(
                            "One or more Colima, container, or image operations are currently in progress. Keep Colima UI running in the background to let them finish, or quit anyway?",
                        )
                        .size(13.0)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, palette, "Continue in Background").clicked() {
                                close_modal = true;
                            }
                            if destructive_button(ui, palette, "Quit Anyway", true).clicked() {
                                *confirm_quit = true;
                                close_modal = true;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    });
                });
        }
        None => {}
    }

    if close_modal {
        *modal = None;
    }
}

fn execute_destructive_action(
    action: DestructiveActionKind,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    rt: &tokio::runtime::Handle,
) {
    match action {
        DestructiveActionKind::DeleteProfile(name) => {
            let store = Arc::clone(profile_store);
            rt.spawn(async move { store.delete(&name).await });
        }
        DestructiveActionKind::KillContainer { id } => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.kill(&id).await });
        }
        DestructiveActionKind::RemoveContainer { id, force } => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove(&id, force).await });
        }
        DestructiveActionKind::RemoveContainerGroup(group) => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove_group(&group).await });
        }
        DestructiveActionKind::BulkRemoveSelectedContainers => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove_selected().await });
        }
        DestructiveActionKind::PruneContainers => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.prune_containers().await });
        }
        DestructiveActionKind::RemoveImage { reference, force } => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove(&reference, force).await });
        }
        DestructiveActionKind::PruneDanglingImages => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_dangling().await });
        }
        DestructiveActionKind::PruneAllUnusedImages => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_unused().await });
        }
        DestructiveActionKind::RemoveVolume(name) => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove_volume(&name).await });
        }
        DestructiveActionKind::PruneVolumes => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_volumes().await });
        }
    }
}

pub fn render_new_profile_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut NewProfileSheetState,
    profile_store: &Arc<ProfileStore>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;

    let (existing_names, is_in_flight) = {
        let st = profile_store.state();
        let names: HashSet<String> = st.profiles.iter().map(|p| p.name.clone()).collect();
        let in_flight = st.is_in_flight(&state.config.name);
        (names, in_flight)
    };

    let all_errors = state.config.validate(&existing_names, host);
    let visible_errors: Vec<&ProfileValidationError> = all_errors
        .iter()
        .filter(|err| {
            if matches!(err, ProfileValidationError::EmptyName) {
                state.has_edited_name || state.attempted_submit
            } else {
                true
            }
        })
        .collect();
    let can_create = all_errors.is_empty() && !is_in_flight;

    ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
        ui.label(
            RichText::new("QUICK PRESETS")
                .size(10.5)
                .strong()
                .color(palette.text_secondary),
        );
        ui.add_space(4.0);
        let presets = [
            ("Lightweight", "2C · 2G", 2, 2, 40, false),
            (
                "Standard",
                "4C · 4G",
                4.min(host.cpu_count),
                4.min(host.memory_gb.saturating_sub(2).max(2)),
                60,
                false,
            ),
            (
                "Power Dev",
                "6C · 8G",
                6.min(host.cpu_count),
                8.min(host.memory_gb.saturating_sub(2).max(2)),
                100,
                false,
            ),
            (
                "K8s Lab",
                "4C · 8G · K8s",
                4.min(host.cpu_count),
                8.min(host.memory_gb.saturating_sub(2).max(2)),
                80,
                true,
            ),
        ];

        ui.horizontal(|ui| {
            for (title, sub, cpu, mem, disk, k8s) in presets {
                let selected = state.config.cpu == cpu
                    && state.config.memory_gb == mem
                    && state.config.disk_gb == disk
                    && state.config.kubernetes == k8s;
                let btn = egui::Button::new(format!("{title}\n{sub}"))
                    .fill(if selected {
                        palette.accent.gamma_multiply(0.18)
                    } else {
                        palette.surface_inset
                    })
                    .stroke(egui::Stroke::new(
                        1.0,
                        if selected {
                            palette.accent
                        } else {
                            palette.border
                        },
                    ));
                if ui.add(btn).clicked() {
                    state.config.cpu = cpu;
                    state.config.memory_gb = mem;
                    state.config.disk_gb = disk;
                    state.config.kubernetes = k8s;
                }
            }
        });

        ui.add_space(10.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.label(RichText::new("Profile Identity").strong());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Name:");
                let resp = ui.add(
                    TextEdit::singleline(&mut state.config.name)
                        .hint_text("e.g. dev")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(180.0),
                );
                if resp.changed() && !state.config.name.is_empty() {
                    state.has_edited_name = true;
                }
                ui.add_space(10.0);
                ui.label("VM:");
                segmented_control(ui, palette, &VMType::ALL, &mut state.config.vm_type, |v| {
                    v.display_name()
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Runtime:");
                segmented_control(
                    ui,
                    palette,
                    &ContainerRuntime::ALL,
                    &mut state.config.runtime,
                    |r| r.as_str(),
                );
                ui.add_space(10.0);
                ui.label("Arch:");
                segmented_control(
                    ui,
                    palette,
                    &VMArchitecture::ALL,
                    &mut state.config.arch,
                    |a| a.as_str(),
                );
            });
        });

        ui.add_space(10.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Compute Allocation").strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    meta_chip(
                        ui,
                        palette,
                        &format!("Host: {} CPUs · {} GB RAM", host.cpu_count, host.memory_gb),
                        true,
                        None,
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("CPU cores:");
                ui.add(
                    DragValue::new(&mut state.config.cpu)
                        .range(1..=(host.cpu_count * 2).max(1))
                        .suffix(" vCPU"),
                );
                ui.add_space(12.0);
                ui.label("Memory:");
                ui.add(
                    DragValue::new(&mut state.config.memory_gb)
                        .range(1..=host.memory_gb.max(2))
                        .suffix(" GB"),
                );
                ui.add_space(12.0);
                ui.label("Disk:");
                ui.add(
                    DragValue::new(&mut state.config.disk_gb)
                        .range(5..=2048)
                        .speed(5)
                        .suffix(" GB"),
                );
            });
        });

        ui.add_space(10.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.label(RichText::new("Features").strong());
            ui.add_space(6.0);
            ui.checkbox(&mut state.config.kubernetes, "Enable Kubernetes (--kubernetes)");
            ui.checkbox(
                &mut state.config.rosetta,
                "Enable Rosetta x86_64 emulation (--vz-rosetta)",
            );
            ui.checkbox(
                &mut state.config.network_address,
                "Assign reachable IP address (--network-address)",
            );
        });

        if !visible_errors.is_empty() {
            ui.add_space(8.0);
            let combined = visible_errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            notice_banner(ui, palette, NoticeKind::Error, &combined, false);
        }
    });

    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new("COMMAND PREVIEW")
            .size(10.5)
            .strong()
            .color(palette.text_secondary),
    );
    command_preview_box(ui, palette, &state.config.command_preview("colima"));

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let create_btn = ui.add_enabled(
                can_create,
                egui::Button::new(RichText::new("Create & Start").strong().color(egui::Color32::WHITE))
                    .fill(palette.accent),
            );
            if create_btn.clicked() {
                state.attempted_submit = true;
                if can_create {
                    let pending = state.config.clone();
                    {
                        let mut st = profile_store.state();
                        st.sidebar_selection = Some(SidebarSelection::Overview(pending.name.clone()));
                        st.selected_profile_tab = ProfileTab::Logs;
                    }
                    let store = Arc::clone(profile_store);
                    rt.spawn(async move {
                        store.create_and_start(pending).await;
                    });
                    should_close = true;
                }
            }
            if secondary_button(ui, palette, "Cancel").clicked() {
                should_close = true;
            }
        });
    });

    should_close
}

pub fn render_run_container_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut RunContainerSheetState,
    image_store: &Arc<ImageStore>,
    container_store: &Arc<ContainerStore>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;
    let errors = state.config.validate();
    let can_run = errors.is_empty() && !state.is_submitting;

    let image_error = image_store.state().last_error.clone();

    ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
        if let Some(err) = image_error
            && notice_banner(ui, palette, NoticeKind::Error, &err, true)
        {
            image_store.dismiss_error();
        }

        colima_card(ui, palette, 12, None, |ui| {
            ui.label(RichText::new("Container").strong());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Image:");
                ui.add(
                    TextEdit::singleline(&mut state.config.image)
                        .hint_text("nginx:latest")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(340.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Name (optional):");
                ui.add(
                    TextEdit::singleline(&mut state.config.name)
                        .hint_text("my-container")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(290.0),
                );
            });
        });

        ui.add_space(8.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Port Mappings").strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "+ Add port").clicked() {
                        state.config.port_mappings.push(PortMappingEntry::default());
                    }
                });
            });
            let mut remove_idx = None;
            for (idx, mapping) in state.config.port_mappings.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut mapping.host_port)
                            .hint_text("Host (8080)")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(120.0),
                    );
                    ui.label(":");
                    ui.add(
                        TextEdit::singleline(&mut mapping.container_port)
                            .hint_text("Container (80)")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(120.0),
                    );
                    if destructive_button(ui, palette, "Remove", false).clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                state.config.port_mappings.remove(idx);
            }
        });

        ui.add_space(8.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Environment Variables").strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "+ Add variable").clicked() {
                        state.config.env_vars.push(EnvVarEntry::default());
                    }
                });
            });
            let mut remove_idx = None;
            for (idx, env) in state.config.env_vars.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut env.key)
                            .hint_text("KEY")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(150.0),
                    );
                    ui.label("=");
                    ui.add(
                        TextEdit::singleline(&mut env.value)
                            .hint_text("value")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(190.0),
                    );
                    if destructive_button(ui, palette, "Remove", false).clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                state.config.env_vars.remove(idx);
            }
        });

        ui.add_space(8.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Volume Mounts").strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "+ Add mount").clicked() {
                        state.config.volume_mounts.push(VolumeMountEntry::default());
                    }
                });
            });
            let mut remove_idx = None;
            for (idx, mount) in state.config.volume_mounts.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut mount.host_path)
                            .hint_text("Host folder path")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(250.0),
                    );
                    if secondary_button(ui, palette, "Choose…").clicked()
                        && let Some(folder) = rfd::FileDialog::new().pick_folder()
                    {
                        mount.host_path = folder.to_string_lossy().into_owned();
                    }
                    if destructive_button(ui, palette, "Remove", false).clicked() {
                        remove_idx = Some(idx);
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut mount.container_path)
                            .hint_text("Container path (e.g. /usr/share/nginx/html)")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(290.0),
                    );
                    ui.checkbox(&mut mount.read_only, "Read-only");
                });
                ui.add_space(4.0);
            }
            if let Some(idx) = remove_idx {
                state.config.volume_mounts.remove(idx);
            }
        });

        ui.add_space(8.0);
        colima_card(ui, palette, 12, None, |ui| {
            ui.label(RichText::new("Execution Options").strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Restart policy:");
                ComboBox::from_id_salt("run_container_restart_policy")
                    .selected_text(state.config.restart_policy.as_str())
                    .show_ui(ui, |ui| {
                        for policy in RestartPolicy::ALL {
                            ui.selectable_value(
                                &mut state.config.restart_policy,
                                policy,
                                policy.as_str(),
                            );
                        }
                    });
            });
            ui.checkbox(&mut state.config.detached, "Run detached (-d)");
            ui.checkbox(
                &mut state.config.auto_remove,
                "Auto-remove when container exits (--rm)",
            );
        });

        if !errors.is_empty() {
            ui.add_space(8.0);
            notice_banner(ui, palette, NoticeKind::Error, &errors.join("\n"), false);
        }
    });

    ui.add_space(6.0);
    ui.separator();
    ui.label(
        RichText::new("COMMAND PREVIEW")
            .size(10.5)
            .strong()
            .color(palette.text_secondary),
    );
    command_preview_box(
        ui,
        palette,
        &state.config.command_preview(state.context_name.as_deref()),
    );

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let run_btn = ui.add_enabled(
                can_run,
                egui::Button::new(RichText::new("Run").strong().color(egui::Color32::WHITE))
                    .fill(palette.accent),
            );
            if run_btn.clicked() {
                state.is_submitting = true;
                let config = state.config.clone();
                let img_store = Arc::clone(image_store);
                let ctr_store = Arc::clone(container_store);
                rt.spawn(async move {
                    if img_store.run_container(&config).await {
                        ctr_store.refresh(false).await;
                        let active = ctr_store.state().active_container_images();
                        img_store.sync_in_use(active);
                    }
                });
                should_close = true;
            }
            if secondary_button(ui, palette, "Cancel").clicked() {
                should_close = true;
            }
        });
    });

    should_close
}

pub fn render_tag_image_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut TagImageSheetState,
    image_store: &Arc<ImageStore>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;
    let source_ref = if state.image.is_dangling() {
        state.image.id.clone()
    } else {
        state.image.display_reference()
    };
    let trimmed = state.target_reference.trim().to_string();
    let valid = crate::models::image::ImageTagValidator::is_valid(&trimmed);
    let in_flight = image_store.state().is_in_flight(&source_ref);

    colima_card(ui, palette, 14, None, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Source:").strong());
            ui.label(
                RichText::new(format!(
                    "{} ({})",
                    state.image.display_reference(),
                    state.image.short_id()
                ))
                .monospace(),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Target (repo[:tag]):").strong());
            ui.add(
                TextEdit::singleline(&mut state.target_reference)
                    .hint_text("myrepo/app:v1.0")
                    .font(egui::TextStyle::Monospace)
                    .desired_width(250.0),
            );
        });
    });

    if !trimmed.is_empty() && !valid {
        ui.add_space(8.0);
        notice_banner(
            ui,
            palette,
            NoticeKind::Error,
            "Enter a valid reference in repo[:tag] format using lowercase repository characters.",
            false,
        );
    }

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let tag_btn = ui.add_enabled(
                valid && !state.is_submitting && !in_flight,
                egui::Button::new(RichText::new("Tag").strong().color(egui::Color32::WHITE))
                    .fill(palette.accent),
            );
            if tag_btn.clicked() {
                state.is_submitting = true;
                let store = Arc::clone(image_store);
                let src = source_ref.clone();
                let tgt = trimmed.clone();
                rt.spawn(async move {
                    store.tag(&src, &tgt).await;
                });
                should_close = true;
            }
            if secondary_button(ui, palette, "Cancel").clicked() {
                should_close = true;
            }
        });
    });

    should_close
}

pub fn render_image_inspect_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut ImageInspectSheetState,
    image_store: &Arc<ImageStore>,
) -> bool {
    let mut should_close = false;
    let (inspect_info, history) = {
        let st = image_store.state();
        let inspect = if st.inspected_image_id.as_deref() == Some(state.image.id.as_str()) {
            st.inspect_info.clone()
        } else {
            None
        };
        (inspect, st.history_layers.clone())
    };

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(state.image.display_reference()).strong().size(15.0));
            ui.label(
                RichText::new(format!("ID: {} · {}", state.image.short_id(), state.image.size))
                    .monospace()
                    .size(11.5)
                    .color(palette.text_secondary),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if primary_button(ui, palette, "Done").clicked() {
                should_close = true;
            }
        });
    });
    ui.separator();

    ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
        ui.label(RichText::new("Inspect Metadata").strong());
        ui.add_space(6.0);
        if let Some(info) = inspect_info {
            colima_card(ui, palette, 12, None, |ui| {
                metadata_row(ui, palette, "OS / Arch", &format!("{} / {}", info.os, info.architecture));
                metadata_row(ui, palette, "Created", if info.created.is_empty() { "—" } else { &info.created });
                metadata_row(
                    ui,
                    palette,
                    "Entrypoint",
                    &if info.entrypoint.is_empty() {
                        "—".to_string()
                    } else {
                        info.entrypoint.join(" ")
                    },
                );
                metadata_row(
                    ui,
                    palette,
                    "Cmd",
                    &if info.cmd.is_empty() {
                        "—".to_string()
                    } else {
                        info.cmd.join(" ")
                    },
                );
                metadata_row(
                    ui,
                    palette,
                    "Exposed Ports",
                    &if info.exposed_ports.is_empty() {
                        "—".to_string()
                    } else {
                        info.exposed_ports.join(", ")
                    },
                );
            });

            if !info.env.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("Environment").strong());
                colima_card(ui, palette, 10, None, |ui| {
                    for (idx, entry) in info.env.iter().enumerate() {
                        let (k, v) = entry.split_once('=').unwrap_or((entry.as_str(), ""));
                        let env_var = ContainerEnvVar::new(k, v);
                        let is_secret = env_var.is_secret();
                        let revealed = !is_secret || state.revealed_env_indices.contains(&idx);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&env_var.key).monospace().strong().size(11.5));
                            ui.label(
                                RichText::new(if revealed { &env_var.value } else { "••••••••" })
                                    .monospace()
                                    .size(11.5),
                            );
                            if is_secret
                                && ui
                                    .small_button(if revealed { "Hide" } else { "Reveal" })
                                    .clicked()
                            {
                                if state.revealed_env_indices.contains(&idx) {
                                    state.revealed_env_indices.remove(&idx);
                                } else {
                                    state.revealed_env_indices.insert(idx);
                                }
                            }
                        });
                    }
                });
            }
        } else {
            ui.spinner();
            ui.label("Loading inspect metadata…");
        }

        ui.add_space(12.0);
        ui.label(RichText::new(format!("Layer History ({})", history.len())).strong());
        ui.add_space(6.0);
        if history.is_empty() {
            colima_card(ui, palette, 12, None, |ui| {
                ui.label("No layer history available.");
            });
        } else {
            for layer in history {
                colima_card(ui, palette, 10, None, |ui| {
                    ui.horizontal(|ui| {
                        let id_label = if layer.id.is_empty() {
                            "<missing>"
                        } else {
                            &layer.id
                        };
                        ui.label(RichText::new(id_label).monospace().strong().size(11.5));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(&layer.created_since)
                                    .size(11.0)
                                    .color(palette.text_secondary),
                            );
                            meta_chip(ui, palette, &layer.size, true, None);
                        });
                    });
                    if !layer.created_by.is_empty() {
                        ui.label(
                            RichText::new(&layer.created_by)
                                .monospace()
                                .size(11.0)
                                .color(palette.text_secondary),
                        );
                    }
                });
                ui.add_space(6.0);
            }
        }
    });

    should_close
}

fn metadata_row(ui: &mut Ui, palette: &ColimaPalette, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(11.5)
                .strong()
                .color(palette.text_secondary),
        );
        ui.label(RichText::new(value).monospace().size(11.5));
    });
}

pub fn render_confirm_destructive_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    conf: &mut DestructiveConfirmation,
) -> (bool, bool) {
    let mut should_close = false;
    let mut confirmed = false;

    ui.label(RichText::new(&conf.message).size(13.0).color(palette.text_secondary));
    ui.add_space(10.0);

    if let Some(required) = conf.required_text.clone() {
        colima_card(ui, palette, 10, Some(palette.destructive), |ui| {
            ui.label(RichText::new(format!("Type '{required}' to confirm:")).strong());
            ui.add(
                TextEdit::singleline(&mut conf.typed_text)
                    .hint_text(&required)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY),
            );
        });
        ui.add_space(10.0);
    }

    ui.separator();
    ui.add_space(6.0);
    let can_confirm = conf.can_confirm();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let confirm_btn = ui.add_enabled(
                can_confirm,
                egui::Button::new(
                    RichText::new(&conf.confirm_label)
                        .strong()
                        .color(egui::Color32::WHITE),
                )
                .fill(palette.destructive_button),
            );
            if confirm_btn.clicked() {
                confirmed = true;
                should_close = true;
            }
            if secondary_button(ui, palette, "Cancel").clicked() {
                should_close = true;
            }
        });
    });

    (should_close, confirmed)
}

pub fn render_settings_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile_store: &Arc<ProfileStore>,
    settings: &Arc<Mutex<AppSettings>>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;

    ui.horizontal(|ui| {
        brand_mark(ui, palette, 38.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Colima UI").strong().size(15.0));
                meta_chip(ui, palette, "v0.1.0", true, Some(palette.accent));
            });
            ui.label(
                RichText::new("Native macOS container & VM manager (Rust)")
                    .size(11.5)
                    .color(palette.text_secondary),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if primary_button(ui, palette, "Done").clicked() {
                should_close = true;
            }
        });
    });
    ui.separator();

    let (mut mode, mut launch_at_login, launch_err, mut colima_ovr, mut docker_ovr) = {
        let guard = settings.lock().expect("settings lock");
        (
            guard.data.appearance_mode,
            guard.launch_at_login,
            guard.launch_at_login_error.clone(),
            guard.data.colima_path_override.clone(),
            guard.data.docker_path_override.clone(),
        )
    };

    colima_card(ui, palette, 12, None, |ui| {
        ui.label(RichText::new("Appearance").strong());
        ui.add_space(6.0);
        if segmented_control(ui, palette, &AppearanceMode::ALL, &mut mode, |m| m.label()) {
            settings
                .lock()
                .expect("settings lock")
                .set_appearance_mode(mode);
        }
    });

    ui.add_space(8.0);
    colima_card(ui, palette, 12, None, |ui| {
        ui.label(RichText::new("Startup").strong());
        ui.add_space(6.0);
        if ui
            .checkbox(&mut launch_at_login, "Launch Colima UI at login")
            .changed()
        {
            settings
                .lock()
                .expect("settings lock")
                .set_launch_at_login(launch_at_login);
        }
        if let Some(err) = launch_err
            && notice_banner(ui, palette, NoticeKind::Error, &err, false)
        {
            settings
                .lock()
                .expect("settings lock")
                .dismiss_launch_at_login_error();
        }
    });

    ui.add_space(8.0);
    colima_card(ui, palette, 12, None, |ui| {
        ui.label(RichText::new("CLI Binaries").strong());
        ui.add_space(6.0);
        ui.label("colima path override");
        if ui
            .add(
                TextEdit::singleline(&mut colima_ovr)
                    .hint_text("/opt/homebrew/bin/colima")
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            settings
                .lock()
                .expect("settings lock")
                .set_colima_path_override(colima_ovr);
        }
        ui.add_space(6.0);
        ui.label("docker path override");
        if ui
            .add(
                TextEdit::singleline(&mut docker_ovr)
                    .hint_text("/opt/homebrew/bin/docker")
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            settings
                .lock()
                .expect("settings lock")
                .set_docker_path_override(docker_ovr);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Leave blank to resolve from Homebrew paths.")
                    .size(11.5)
                    .color(palette.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary_button(ui, palette, "Re-check Binaries").clicked() {
                    let store = Arc::clone(profile_store);
                    rt.spawn(async move {
                        store.refresh(false).await;
                    });
                }
            });
        });
    });

    should_close
}
