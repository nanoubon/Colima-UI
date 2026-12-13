use std::sync::Arc;

use egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::core::format::format_bytes_binary;
use crate::core::theme::{ColimaMetrics, ColimaPalette};
use crate::models::profile::{ColimaProfile, ColimaStatus};
use crate::models::profile_create::HostCapabilities;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::{
    colima_card, command_preview_box, console_line_text, destructive_button, meta_chip,
    notice_banner, primary_button, profile_status_badge, resource_gauge_card,
    section_header, segmented_control, terminal_header, NoticeKind,
};
use crate::ui::sheets::{ActiveModal, DestructiveActionKind, DestructiveConfirmation};

#[derive(Default)]
pub struct ProfileDetailUiState {
    pub loaded_config_profile: Option<String>,
    pub yaml_text: String,
    pub loaded_text: String,
    pub is_loading_config: bool,
    pub is_saving_config: bool,
    pub load_error: Option<String>,
    pub show_restart_banner: bool,
    pub loaded_status_key: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn render_profile_detail(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
    active_modal: &mut Option<ActiveModal>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) {
    let status_key = format!("{}-{}", profile.name, profile.is_running());
    if ui_state.loaded_status_key.as_deref() != Some(status_key.as_str()) {
        ui_state.loaded_status_key = Some(status_key);
        let store = Arc::clone(profile_store);
        let pname = profile.name.clone();
        rt.spawn(async move {
            store.load_status(&pname).await;
        });
    }

    let (is_in_flight, status, log_lines, mut selected_tab) = {
        let st = profile_store.state();
        (
            st.is_in_flight(&profile.name),
            st.status_by_profile.get(&profile.name).cloned(),
            st.logs_by_profile
                .get(&profile.name)
                .cloned()
                .unwrap_or_default(),
            st.selected_profile_tab,
        )
    };

    // Hero Header
    Frame::new()
        .fill(palette.surface)
        .inner_margin(Margin::symmetric(20, 14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&profile.name)
                        .size(20.0)
                        .strong()
                        .color(palette.text_primary),
                );
                profile_status_badge(ui, palette, profile.status);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let del_btn = ui.add_enabled(
                        !is_in_flight,
                        egui::Button::new(
                            RichText::new("Delete")
                                .strong()
                                .color(palette.destructive),
                        )
                        .fill(palette.destructive_fill)
                        .stroke(Stroke::new(1.0, palette.destructive.gamma_multiply(0.35))),
                    );
                    if del_btn.clicked() {
                        *active_modal = Some(ActiveModal::ConfirmDestructive(
                            DestructiveConfirmation::strong(
                                format!("Delete profile '{}'?", profile.name),
                                format!(
                                    "This permanently deletes the Colima VM, containers, images, and disk data for '{}'. This action cannot be undone.",
                                    profile.name
                                ),
                                profile.name.clone(),
                                "Delete Profile",
                                DestructiveActionKind::DeleteProfile(profile.name.clone()),
                            ),
                        ));
                    }

                    if profile.is_running() {
                        if ui
                            .add_enabled(
                                !is_in_flight,
                                egui::Button::new(
                                    RichText::new("Stop")
                                        .strong()
                                        .color(palette.destructive),
                                )
                                .fill(palette.destructive_fill),
                            )
                            .clicked()
                        {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.stop(&pname).await });
                        }
                        if ui
                            .add_enabled(!is_in_flight, egui::Button::new("Restart"))
                            .clicked()
                        {
                            profile_store.state().selected_profile_tab = ProfileTab::Logs;
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.restart(&pname).await });
                        }
                    } else if ui
                        .add_enabled(
                            !is_in_flight,
                            egui::Button::new(
                                RichText::new("Start VM")
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(palette.accent),
                        )
                        .clicked()
                    {
                        profile_store.state().selected_profile_tab = ProfileTab::Logs;
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.start(&pname).await });
                    }

                    if ui
                        .add_enabled(
                            profile.is_running() && !is_in_flight,
                            egui::Button::new("Open shell"),
                        )
                        .clicked()
                    {
                        profile_store.open_shell(&profile.name);
                    }

                    if is_in_flight {
                        ui.spinner();
                    }
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if segmented_control(ui, palette, &ProfileTab::ALL, &mut selected_tab, |t| {
                    t.title()
                }) {
                    profile_store.state().selected_profile_tab = selected_tab;
                }
                if !log_lines.is_empty() {
                    meta_chip(
                        ui,
                        palette,
                        &format!("{} logs", log_lines.len()),
                        true,
                        if is_in_flight {
                            Some(palette.running_dot)
                        } else {
                            None
                        },
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    meta_chip(ui, palette, &profile.docker_context_name(), true, None);
                    if let Some(mt) = status.as_ref().and_then(|s| s.mount_type.as_deref())
                        && !mt.is_empty()
                    {
                        meta_chip(ui, palette, mt, true, None);
                    }
                    if let Some(arch) = status
                        .as_ref()
                        .and_then(|s| s.arch.as_deref())
                        .or(profile.arch.as_deref())
                        && !arch.is_empty()
                    {
                        meta_chip(ui, palette, arch, true, None);
                    }
                    if let Some(rt_name) = status
                        .as_ref()
                        .and_then(|s| s.runtime.as_deref())
                        .or(profile.runtime.as_deref())
                        && !rt_name.is_empty()
                    {
                        meta_chip(ui, palette, rt_name, true, None);
                    }
                });
            });
        });

    ui.separator();

    match selected_tab {
        ProfileTab::Overview => render_overview_tab(
            ui,
            palette,
            profile,
            status.as_ref(),
            &log_lines,
            is_in_flight,
            profile_store,
            host,
        ),
        ProfileTab::Config => {
            render_config_tab(ui, palette, profile, profile_store, ui_state, rt);
        }
        ProfileTab::Logs => {
            render_logs_tab(
                ui,
                palette,
                profile,
                &log_lines,
                is_in_flight,
                profile_store,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_overview_tab(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    status: Option<&ColimaStatus>,
    log_lines: &[String],
    is_in_flight: bool,
    profile_store: &Arc<ProfileStore>,
    host: HostCapabilities,
) {
    let cpu_cores = status.and_then(|s| s.cpu).or(profile.cpus);
    let cpu_value = cpu_cores
        .map(|c| format!("{c} vCPU"))
        .unwrap_or_else(|| "—".to_string());
    let cpu_fraction = cpu_cores.map(|c| (c as f32 / host.cpu_count.max(1) as f32).clamp(0.0, 1.0));
    let cpu_badge = cpu_fraction.map(|f| format!("{}%", (f * 100.0).round() as i32));

    let mem_bytes = status.and_then(|s| s.memory).or(profile.memory);
    let mem_value = mem_bytes
        .map(format_bytes_binary)
        .unwrap_or_else(|| "—".to_string());
    let mem_fraction = mem_bytes.map(|b| {
        let gb = b as f32 / (1024.0 * 1024.0 * 1024.0);
        (gb / host.memory_gb.max(1) as f32).clamp(0.0, 1.0)
    });
    let mem_badge = mem_fraction.map(|f| format!("{}%", (f * 100.0).round() as i32));

    let disk_value = status
        .and_then(|s| s.disk)
        .or(profile.disk)
        .map(format_bytes_binary)
        .unwrap_or_else(|| "—".to_string());

    let runtime_value = status
        .and_then(|s| s.runtime.as_deref())
        .or(profile.runtime.as_deref())
        .unwrap_or("docker");

    let k8s_enabled = status
        .and_then(|s| s.kubernetes)
        .or(profile.kubernetes)
        == Some(true);

    let driver_name = match status.and_then(|s| s.driver.as_deref()) {
        Some(raw) if !raw.is_empty() => {
            if raw.to_ascii_lowercase().contains("virtualization") {
                "Apple VZ".to_string()
            } else {
                raw.to_string()
            }
        }
        _ => {
            if host.is_apple_silicon {
                "Apple VZ".to_string()
            } else {
                "QEMU".to_string()
            }
        }
    };

    ScrollArea::vertical().show(ui, |ui| {
        Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
            // Row 1: 4 Gauge cards
            ui.columns(4, |cols| {
                resource_gauge_card(
                    &mut cols[0],
                    palette,
                    "CPU",
                    &cpu_value,
                    &format!("of {} cores", host.cpu_count),
                    cpu_badge.as_deref(),
                    cpu_fraction,
                    palette.accent,
                );
                resource_gauge_card(
                    &mut cols[1],
                    palette,
                    "Memory",
                    &mem_value,
                    &format!("of {} GB", host.memory_gb),
                    mem_badge.as_deref(),
                    mem_fraction,
                    palette.memory_tint,
                );
                let mount_sub = status
                    .and_then(|s| s.mount_type.as_deref())
                    .map(|m| format!("{m} · Dynamic disk"))
                    .unwrap_or_else(|| "Dynamic virtual disk".to_string());
                resource_gauge_card(
                    &mut cols[2],
                    palette,
                    "Storage",
                    &disk_value,
                    &mount_sub,
                    status.and_then(|s| s.mount_type.as_deref()),
                    None,
                    palette.disk_tint,
                );
                let engine_sub = if k8s_enabled {
                    "Kubernetes cluster active"
                } else {
                    "Container runtime ready"
                };
                let engine_badge = if k8s_enabled {
                    Some("K8s")
                } else {
                    status
                        .and_then(|s| s.arch.as_deref())
                        .or(profile.arch.as_deref())
                };
                resource_gauge_card(
                    &mut cols[3],
                    palette,
                    "Engine",
                    runtime_value,
                    engine_sub,
                    engine_badge,
                    None,
                    palette.running_dot,
                );
            });

            ui.add_space(14.0);
            ui.columns(2, |cols| {
                // Left column: Quick Launchpad + Hardware Matrix
                colima_card(&mut cols[0], palette, 14, None, |ui| {
                    section_header(ui, palette, "Quick Launchpad", |_| {});
                    ui.add_space(8.0);
                    ui.columns(2, |tiles| {
                        if tiles[0]
                            .add_enabled(
                                profile.is_running(),
                                egui::Button::new("Open Shell\nTerminal SSH")
                                    .min_size(egui::vec2(tiles[0].available_width(), 44.0)),
                            )
                            .clicked()
                        {
                            profile_store.open_shell(&profile.name);
                        }
                        if tiles[1]
                            .add_enabled(
                                profile.is_running(),
                                egui::Button::new("Containers\nStacks & logs")
                                    .min_size(egui::vec2(tiles[1].available_width(), 44.0)),
                            )
                            .clicked()
                        {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Containers(profile.name.clone()));
                        }
                    });
                    ui.add_space(6.0);
                    ui.columns(2, |tiles| {
                        if tiles[0]
                            .add_enabled(
                                profile.is_running(),
                                egui::Button::new("Images\nLayers & pull")
                                    .min_size(egui::vec2(tiles[0].available_width(), 44.0)),
                            )
                            .clicked()
                        {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Images(profile.name.clone()));
                        }
                        if tiles[1]
                            .add(
                                egui::Button::new("Config\ncolima.yaml")
                                    .min_size(egui::vec2(tiles[1].available_width(), 44.0)),
                            )
                            .clicked()
                        {
                            profile_store.state().selected_profile_tab = ProfileTab::Config;
                        }
                    });
                });

                cols[0].add_space(12.0);
                colima_card(&mut cols[0], palette, 14, None, |ui| {
                    section_header(ui, palette, "Virtualization & Architecture", |_| {});
                    ui.add_space(8.0);
                    ui.columns(2, |tiles| {
                        hardware_tile(&mut tiles[0], palette, "HYPERVISOR", &driver_name);
                        hardware_tile(
                            &mut tiles[1],
                            palette,
                            "ARCH",
                            status
                                .and_then(|s| s.arch.as_deref())
                                .or(profile.arch.as_deref())
                                .unwrap_or("—"),
                        );
                    });
                    ui.add_space(6.0);
                    ui.columns(2, |tiles| {
                        hardware_tile(
                            &mut tiles[0],
                            palette,
                            "FILESYSTEM",
                            status.and_then(|s| s.mount_type.as_deref()).unwrap_or("—"),
                        );
                        hardware_tile(
                            &mut tiles[1],
                            palette,
                            "KUBERNETES",
                            if k8s_enabled { "Enabled" } else { "Disabled" },
                        );
                    });
                });

                // Right column: Sockets & Endpoints + Console Activity
                colima_card(&mut cols[1], palette, 14, None, |ui| {
                    section_header(ui, palette, "Sockets & CLI Endpoints", |_| {});
                    ui.add_space(8.0);
                    endpoint_row(ui, palette, "DOCKER CONTEXT", &profile.docker_context_name());
                    if let Some(addr) = status
                        .and_then(|s| s.address.as_deref())
                        .or(profile.address.as_deref())
                        && !addr.is_empty()
                    {
                        ui.add_space(6.0);
                        endpoint_row(ui, palette, "VM IP ADDRESS", addr);
                    }
                    if let Some(sock) = status.and_then(|s| s.docker_socket.as_deref())
                        && !sock.is_empty()
                    {
                        ui.add_space(6.0);
                        endpoint_row(ui, palette, "DOCKER SOCKET", sock);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("SHELL EXPORT")
                                .size(10.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        command_preview_box(
                            ui,
                            palette,
                            &format!("export DOCKER_HOST=\"{sock}\""),
                        );
                    }
                    if let Some(csock) = status.and_then(|s| s.containerd_socket.as_deref())
                        && !csock.is_empty()
                    {
                        ui.add_space(6.0);
                        endpoint_row(ui, palette, "CONTAINERD SOCKET", csock);
                    }
                });

                cols[1].add_space(12.0);
                colima_card(&mut cols[1], palette, 14, None, |ui| {
                    section_header(ui, palette, "Console Activity", |ui| {
                        if ui.link("Open Console →").clicked() {
                            profile_store.state().selected_profile_tab = ProfileTab::Logs;
                        }
                    });
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(palette.console_background)
                        .stroke(Stroke::new(1.0, palette.console_border))
                        .corner_radius(CornerRadius::same(10))
                        .show(ui, |ui| {
                            terminal_header(
                                ui,
                                palette,
                                &format!("colima · {}", profile.name),
                                is_in_flight,
                                |_| {},
                            );
                            Frame::new().inner_margin(Margin::same(10)).show(ui, |ui| {
                                if log_lines.is_empty() {
                                    console_line_text(
                                        ui,
                                        palette,
                                        &format!("$ colima status -p {}", profile.name),
                                    );
                                    console_line_text(
                                        ui,
                                        palette,
                                        &format!(
                                            "INFO  Profile '{}' is {} ({}, {}, {}).",
                                            profile.name,
                                            profile.status.as_str().to_ascii_lowercase(),
                                            runtime_value,
                                            cpu_value,
                                            mem_value
                                        ),
                                    );
                                } else {
                                    let start = log_lines.len().saturating_sub(3);
                                    for line in &log_lines[start..] {
                                        console_line_text(ui, palette, line);
                                    }
                                }
                            });
                        });
                });
            });
        });
    });
}

fn hardware_tile(ui: &mut Ui, palette: &ColimaPalette, title: &str, value: &str) {
    Frame::new()
        .fill(palette.surface_inset)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(10.0)
                    .strong()
                    .color(palette.text_secondary),
            );
            ui.label(
                RichText::new(value)
                    .size(13.0)
                    .strong()
                    .color(palette.text_primary),
            );
        });
}

fn endpoint_row(ui: &mut Ui, palette: &ColimaPalette, label: &str, value: &str) {
    Frame::new()
        .fill(palette.surface_inset)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(label)
                            .size(10.0)
                            .strong()
                            .color(palette.text_secondary),
                    );
                    ui.label(RichText::new(value).monospace().size(11.5));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Copy").clicked() {
                        ui.ctx().copy_text(value.to_string());
                    }
                });
            });
        });
}

use egui::CornerRadius;

fn render_config_tab(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
    rt: &tokio::runtime::Handle,
) {
    if ui_state.loaded_config_profile.as_deref() != Some(profile.name.as_str()) {
        ui_state.loaded_config_profile = Some(profile.name.clone());
        ui_state.show_restart_banner = false;
        trigger_config_reload(profile, profile_store, ui_state, rt);
    }

    let has_unsaved = ui_state.yaml_text != ui_state.loaded_text;
    let config_path = profile_store
        .config_file_path(&profile.name)
        .to_string_lossy()
        .into_owned();
    let is_in_flight = profile_store.state().is_in_flight(&profile.name);

    Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
        if ui_state.show_restart_banner {
            colima_card(ui, palette, 12, Some(palette.accent), |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Configuration saved").strong());
                        ui.label(
                            RichText::new(format!(
                                "Restart '{}' to apply changes written to colima.yaml.",
                                profile.name
                            ))
                            .size(12.0)
                            .color(palette.text_secondary),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if profile.is_running()
                            && !is_in_flight
                            && primary_button(ui, palette, "Restart Profile").clicked()
                        {
                            ui_state.show_restart_banner = false;
                            profile_store.state().selected_profile_tab = ProfileTab::Logs;
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.restart(&pname).await });
                        }
                    });
                });
            });
            ui.add_space(10.0);
        }

        if let Some(err) = ui_state.load_error.clone()
            && notice_banner(ui, palette, NoticeKind::Error, &err, true)
        {
            ui_state.load_error = None;
        }

        Frame::new()
            .fill(palette.console_background)
            .stroke(Stroke::new(1.0, palette.console_border))
            .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
            .show(ui, |ui| {
                terminal_header(ui, palette, &config_path, false, |ui| {
                    if ui
                        .add_enabled(
                            !ui_state.is_loading_config && !ui_state.is_saving_config && has_unsaved,
                            egui::Button::new(
                                RichText::new("Save").strong().color(egui::Color32::WHITE),
                            )
                            .fill(palette.accent),
                        )
                        .clicked()
                    {
                        ui_state.is_saving_config = true;
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        let text = ui_state.yaml_text.clone();
                        let res = rt.block_on(async move { store.write_config(&text, &pname).await });
                        ui_state.is_saving_config = false;
                        match res {
                            Ok(()) => {
                                ui_state.loaded_text = ui_state.yaml_text.clone();
                                profile_store.state().config_drafts.remove(&profile.name);
                                ui_state.show_restart_banner = true;
                                ui_state.load_error = None;
                            }
                            Err(err) => {
                                ui_state.load_error =
                                    Some(format!("Failed to save colima.yaml: {err}"));
                            }
                        }
                    }

                    if ui
                        .add_enabled(
                            !ui_state.is_loading_config && !ui_state.is_saving_config,
                            egui::Button::new("Reload"),
                        )
                        .clicked()
                    {
                        profile_store.state().config_drafts.remove(&profile.name);
                        trigger_config_reload(profile, profile_store, ui_state, rt);
                    }

                    if ui.small_button("Copy path").clicked() {
                        ui.ctx().copy_text(config_path.clone());
                    }

                    if has_unsaved {
                        meta_chip(ui, palette, "Unsaved", false, Some(palette.warning_dot));
                    }
                });

                ScrollArea::vertical().show(ui, |ui| {
                    let resp = ui.add_sized(
                        ui.available_size(),
                        TextEdit::multiline(&mut ui_state.yaml_text)
                            .font(egui::TextStyle::Monospace)
                            .code_editor(),
                    );
                    if resp.changed() && !ui_state.is_loading_config {
                        let mut st = profile_store.state();
                        if ui_state.yaml_text == ui_state.loaded_text {
                            st.config_drafts.remove(&profile.name);
                        } else {
                            st.config_drafts
                                .insert(profile.name.clone(), ui_state.yaml_text.clone());
                        }
                    }
                });
            });
    });
}

fn trigger_config_reload(
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
    rt: &tokio::runtime::Handle,
) {
    ui_state.is_loading_config = true;
    ui_state.load_error = None;
    let store = Arc::clone(profile_store);
    let pname = profile.name.clone();
    let res = rt.block_on(async move { store.read_config(&pname).await });
    ui_state.is_loading_config = false;
    let draft = profile_store.state().config_drafts.get(&profile.name).cloned();
    match res {
        Ok(contents) => {
            ui_state.loaded_text = contents.clone();
            ui_state.yaml_text = draft.unwrap_or(contents);
        }
        Err(err) => {
            ui_state.loaded_text.clear();
            ui_state.yaml_text = draft.unwrap_or_default();
            ui_state.load_error = Some(format!("Unable to read colima.yaml: {err}"));
        }
    }
}

fn render_logs_tab(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    lines: &[String],
    is_in_flight: bool,
    profile_store: &Arc<ProfileStore>,
) {
    Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
        Frame::new()
            .fill(palette.console_background)
            .stroke(Stroke::new(1.0, palette.console_border))
            .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
            .show(ui, |ui| {
                terminal_header(
                    ui,
                    palette,
                    &format!("colima — {} ({} lines)", profile.name, lines.len()),
                    is_in_flight,
                    |ui| {
                        if ui
                            .add_enabled(!lines.is_empty(), egui::Button::new("Clear"))
                            .clicked()
                        {
                            profile_store.clear_logs(&profile.name);
                        }
                        if ui
                            .add_enabled(!lines.is_empty(), egui::Button::new("Copy"))
                            .clicked()
                        {
                            ui.ctx().copy_text(lines.join("\n"));
                        }
                        if is_in_flight
                            && destructive_button(ui, palette, "Cancel", false).clicked()
                        {
                            profile_store.cancel_action(&profile.name);
                        }
                    },
                );

                ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        Frame::new().inner_margin(Margin::same(14)).show(ui, |ui| {
                            if lines.is_empty() {
                                ui.label(
                                    RichText::new("No output yet.")
                                        .monospace()
                                        .strong()
                                        .color(egui::Color32::from_rgba_unmultiplied(
                                            255, 255, 255, 195,
                                        )),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Start or restart '{}' to stream live VM provisioning output.",
                                        profile.name
                                    ))
                                    .monospace()
                                    .size(11.5)
                                    .color(egui::Color32::from_rgba_unmultiplied(
                                        255, 255, 255, 115,
                                    )),
                                );
                            } else {
                                for (idx, line) in lines.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{:>3}", idx + 1))
                                                .monospace()
                                                .size(11.0)
                                                .color(egui::Color32::from_rgba_unmultiplied(
                                                    255, 255, 255, 72,
                                                )),
                                        );
                                        console_line_text(ui, palette, line);
                                    });
                                }
                            }
                        });
                    });
            });
    });
}
