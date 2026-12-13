use std::sync::{Arc, Mutex};

use egui::{
    Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense, TextEdit, Ui, Vec2,
};

use crate::core::format::format_bytes_binary;
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::profile::{ColimaProfile, ColimaStatus};
use crate::models::profile_create::HostCapabilities;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::heading_text;
use crate::ui::components::{
    caption_text, colima_card, console_line_text, copy_button, destructive_button_enabled,
    launchpad_tile, meta_chip, primary_icon_button, profile_status_badge, resource_gauge_card, secondary_button_enabled,
    section_header, segmented_control, status_pill, StatBadge, UiIcon, BUTTON_HEIGHT, CONSOLE_DOTS,
    TILE_HEIGHT, notice_banner, primary_button_enabled, NoticeKind,
};
use crate::ui::sheets::{ActiveModal, DestructiveActionKind, DestructiveConfirmation};

pub enum ConfigIoResult {
    Loaded {
        profile: String,
        result: Result<String, String>,
    },
    Saved {
        profile: String,
        result: Result<(), String>,
    },
}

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
    pub pending_config_io: Arc<Mutex<Option<ConfigIoResult>>>,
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

    // Page layout measured from design-system/colima-ui/pages/overview-mockup.png.
    ui.spacing_mut().item_spacing.y = 0.0;
    let page_margin = Margin { left: 34, right: 32, top: 33, bottom: 0 };
    Frame::new().inner_margin(page_margin).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.spacing_mut().item_spacing.x = 13.0;
            ui.label(heading_text(&profile.name).size(28.0).color(palette.text_primary));
            profile_status_badge(ui, palette, profile.status);
            ui.spacing_mut().item_spacing.x = 6.0;
            if let Some(rt_name) = status
                .as_ref()
                .and_then(|s| s.runtime.as_deref())
                .or(profile.runtime.as_deref())
                && !rt_name.is_empty()
            {
                meta_chip(ui, palette, rt_name, true, None);
            }
            if let Some(arch) = status
                .as_ref()
                .and_then(|s| s.arch.as_deref())
                .or(profile.arch.as_deref())
                && !arch.is_empty()
            {
                meta_chip(ui, palette, arch, true, None);
            }
            meta_chip(ui, palette, &profile.docker_context_name(), true, None);
            if !log_lines.is_empty() && is_in_flight {
                meta_chip(ui, palette, &format!("{} logs", log_lines.len()), true, Some(palette.running_dot));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.spacing_mut().button_padding = Vec2::new(20.0, 6.0);
                if destructive_button_enabled(ui, palette, "Delete", false, !is_in_flight).clicked() {
                    *active_modal = Some(ActiveModal::ConfirmDestructive(DestructiveConfirmation::strong(
                        format!("Delete profile '{}'?", profile.name),
                        format!(
                            "This permanently deletes the Colima VM, containers, images, and disk data for '{}'. This action cannot be undone.",
                            profile.name
                        ),
                        profile.name.clone(),
                        "Delete Profile",
                        DestructiveActionKind::DeleteProfile(profile.name.clone()),
                    )));
                }

                if profile.is_running() {
                    if destructive_button_enabled(ui, palette, "Stop", false, !is_in_flight).clicked() {
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.stop(&pname).await });
                    }
                    if secondary_button_enabled(ui, palette, "Restart", !is_in_flight).clicked() {
                        profile_store.state().selected_profile_tab = ProfileTab::Logs;
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.restart(&pname).await });
                    }
                } else if primary_icon_button(ui, palette, UiIcon::Play, "Start VM", !is_in_flight).clicked() {
                    profile_store.state().selected_profile_tab = ProfileTab::Logs;
                    let store = Arc::clone(profile_store);
                    let pname = profile.name.clone();
                    rt.spawn(async move { store.start(&pname).await });
                }

                let shell_resp =
                    secondary_button_enabled(ui, palette, "Open Shell", profile.is_running() && !is_in_flight);
                let shell_resp = if !profile.is_running() {
                    shell_resp.on_disabled_hover_text("Start the profile to open an SSH shell")
                } else {
                    shell_resp.on_hover_text("Open VM SSH shell in Terminal")
                };
                if shell_resp.clicked() {
                    profile_store.open_shell(&profile.name);
                }
                if is_in_flight {
                    ui.spinner();
                }
            });
        });

        ui.add_space(27.0);
        if segmented_control(ui, palette, &ProfileTab::ALL, &mut selected_tab, |t| t.title()) {
            profile_store.state().selected_profile_tab = selected_tab;
        }
        ui.add_space(26.0);
    });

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

    let arch_value = status
        .and_then(|s| s.arch.as_deref())
        .or(profile.arch.as_deref())
        .unwrap_or("—");
    let socket_path = status
        .and_then(|s| s.docker_socket.as_deref())
        .filter(|s| !s.is_empty())
        .map(display_socket_path)
        .unwrap_or_else(|| format!("~/.colima/{}/docker.sock", profile.name));

    ScrollArea::vertical().show(ui, |ui| {
        let margin = Margin { left: 34, right: 32, top: 0, bottom: 32 };
        Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(18.0, 0.0);

            // Row 1: stat cards
            ui.columns(4, |cols| {
                resource_gauge_card(
                    &mut cols[0],
                    palette,
                    "CPU",
                    &cpu_value,
                    &format!("of {} cores", host.cpu_count),
                    cpu_badge.as_deref().map_or(StatBadge::None, |b| StatBadge::Pill(b, palette.accent)),
                    cpu_fraction,
                );
                resource_gauge_card(
                    &mut cols[1],
                    palette,
                    "Memory",
                    &mem_value,
                    &format!("of {} GB", host.memory_gb),
                    mem_badge.as_deref().map_or(StatBadge::None, |b| StatBadge::Pill(b, palette.accent)),
                    mem_fraction,
                );
                resource_gauge_card(
                    &mut cols[2],
                    palette,
                    "Storage",
                    &disk_value,
                    "Dynamic virtual disk",
                    StatBadge::Icon(UiIcon::Drive),
                    None,
                );
                let engine_sub = if k8s_enabled { "Kubernetes active" } else { "Container runtime" };
                let engine_badge = if k8s_enabled { "K8s" } else { arch_value };
                resource_gauge_card(
                    &mut cols[3],
                    palette,
                    "Engine",
                    runtime_value,
                    engine_sub,
                    StatBadge::Pill(engine_badge, palette.running_dot),
                    None,
                );
            });

            ui.add_space(26.0);
            // Row 2: launchpad, endpoints, hardware
            ui.columns(3, |cols| {
                overview_card(&mut cols[0], palette, "Quick Launchpad", |ui| {
                    let disabled_tip = Some("Start the VM to use this action");
                    let running = profile.is_running();
                    tile_grid(ui, |tiles| {
                        if launchpad_tile(&mut tiles[0], palette, UiIcon::Terminal, "Open Shell", "Terminal SSH", running, disabled_tip).clicked() {
                            profile_store.open_shell(&profile.name);
                        }
                        if launchpad_tile(&mut tiles[1], palette, UiIcon::Cube, "Containers", "Stacks & logs", running, disabled_tip).clicked() {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Containers(profile.name.clone()));
                        }
                    });
                    ui.add_space(14.0);
                    tile_grid(ui, |tiles| {
                        if launchpad_tile(&mut tiles[0], palette, UiIcon::Layers, "Images", "Layers & pull", running, disabled_tip).clicked() {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Images(profile.name.clone()));
                        }
                        if launchpad_tile(&mut tiles[1], palette, UiIcon::Sliders, "Config", "colima.yaml", true, None).clicked() {
                            profile_store.state().selected_profile_tab = ProfileTab::Config;
                        }
                    });
                });

                overview_card(&mut cols[1], palette, "Sockets & CLI Endpoints", |ui| {
                    let context_name = profile.docker_context_name();
                    endpoint_row(ui, palette, "DOCKER CONTEXT", &context_name, Some(&context_name));
                    ui.add_space(18.0);
                    // Copy gives the shell export that points docker at this socket.
                    let docker_host = status
                        .and_then(|s| s.docker_socket.as_deref())
                        .filter(|s| !s.is_empty())
                        .map(|_| format!("export DOCKER_HOST=\"unix://{}\"", expand_home(&socket_path)));
                    endpoint_row(ui, palette, "DOCKER SOCKET", &socket_path, docker_host.as_deref());
                    if let Some(addr) = status
                        .and_then(|s| s.address.as_deref())
                        .or(profile.address.as_deref())
                        && !addr.is_empty()
                    {
                        ui.add_space(18.0);
                        endpoint_row(ui, palette, "VM IP ADDRESS", addr, Some(addr));
                    }
                    if let Some(csock) = status.and_then(|s| s.containerd_socket.as_deref())
                        && !csock.is_empty()
                    {
                        ui.add_space(18.0);
                        endpoint_row(ui, palette, "CONTAINERD SOCKET", &display_socket_path(csock), None);
                    }
                });

                overview_card(&mut cols[2], palette, "Virtualization & Architecture", |ui| {
                    tile_grid(ui, |tiles| {
                        hardware_tile(&mut tiles[0], palette, "HYPERVISOR", &driver_name, false);
                        hardware_tile(&mut tiles[1], palette, "ARCH", arch_value, true);
                    });
                    ui.add_space(14.0);
                    tile_grid(ui, |tiles| {
                        hardware_tile(
                            &mut tiles[0],
                            palette,
                            "FILESYSTEM",
                            status.and_then(|s| s.mount_type.as_deref()).unwrap_or("—"),
                            false,
                        );
                        hardware_tile(&mut tiles[1], palette, "KUBERNETES", if k8s_enabled { "Enabled" } else { "Disabled" }, false);
                    });
                });
            });

            ui.add_space(26.0);
            // Row 3: console
            Frame::new()
                .fill(palette.console_background)
                .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
                .inner_margin(Margin { left: 26, right: 36, top: 26, bottom: 26 })
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(ui.available_width(), 140.0 - 52.0));
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for c in CONSOLE_DOTS {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 5.0, c);
                        }
                        ui.add_space(9.0);
                        ui.label(
                            RichText::new("Console Activity")
                                .size(18.0)
                                .family(Weight::SemiBold.family())
                                .color(palette.console_title_text),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("colima · {}", profile.name))
                                .monospace()
                                .size(13.0)
                                .color(palette.console_info_text),
                        );
                        if is_in_flight {
                            ui.add_space(8.0);
                            status_pill(ui, "LIVE", palette.running_text, palette.running_fill, palette.running_fill);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let link = ui.add(
                                egui::Button::new(
                                    RichText::new("Open Console →")
                                        .size(13.0)
                                        .family(Weight::Medium.family())
                                        .color(palette.console_info_text),
                                )
                                .frame(false),
                            );
                            if link.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if link.clicked() {
                                profile_store.state().selected_profile_tab = ProfileTab::Logs;
                            }
                        });
                    });
                    ui.add_space(16.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    if log_lines.is_empty() {
                        console_line_text(ui, palette, &format!("$ colima status -p {}", profile.name));
                        console_line_text(
                            ui,
                            palette,
                            &format!(
                                "INFO Profile '{}' is {} ({}, {}, {}).",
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
}

/// White overview card with a Medium 17pt title; min height matches the mockup row.
fn overview_card(ui: &mut Ui, palette: &ColimaPalette, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    colima_card(ui, palette, 26, None, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.spacing_mut().interact_size.y = 0.0;
        let top = ui.cursor().min.y;
        section_header(ui, palette, title, |_| {});
        ui.add_space(17.0);
        add_contents(ui);
        // All cards in the row share the tallest card's height (mockup: 326 with padding).
        let natural = ui.cursor().min.y - top;
        let target = shared_row_height(ui.ctx(), natural).max(326.0 - 52.0);
        ui.add_space((target - natural).max(0.0));
    });
}

/// Tallest natural content height among the overview cards, as of the previous frame.
/// Measured per frame so the row also shrinks when a card loses content.
fn shared_row_height(ctx: &egui::Context, natural: f32) -> f32 {
    let id = egui::Id::unique("overview_card_row_height");
    let frame = ctx.cumulative_frame_nr();
    let (seen_frame, this_max, last_max) = ctx.data(|d| d.get_temp::<(u64, f32, f32)>(id)).unwrap_or((frame, 0.0, 0.0));
    let (this_max, last_max) = if seen_frame == frame { (this_max, last_max) } else { (0.0, this_max) };
    let this_max = this_max.max(natural);
    ctx.data_mut(|d| d.insert_temp(id, (frame, this_max, last_max)));
    if natural > last_max + 0.5 {
        ctx.request_discard("overview cards grew; equalize their heights");
    }
    last_max.max(natural)
}

/// Two equal tiles with the mockup's 14px gap.
fn tile_grid(ui: &mut Ui, add: impl FnOnce(&mut [Ui])) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.columns(2, add);
    });
}

/// `unix:///Users/me/.colima/x/docker.sock` -> `~/.colima/x/docker.sock`.
fn display_socket_path(raw: &str) -> String {
    let path = raw.strip_prefix("unix://").unwrap_or(raw);
    match dirs::home_dir().and_then(|home| path.strip_prefix(&*home.to_string_lossy()).map(str::to_string)) {
        Some(rest) => format!("~{rest}"),
        None => path.to_string(),
    }
}

fn expand_home(path: &str) -> String {
    match (path.strip_prefix('~'), dirs::home_dir()) {
        (Some(rest), Some(home)) => format!("{}{rest}", home.display()),
        _ => path.to_string(),
    }
}

/// Uppercase caption inside overview tiles: the mockup's 14pt in wide windows, stepping down to
/// the 12pt sidebar caption (and then an ellipsis) so it never breaks mid-word in narrow ones.
fn tile_caption(ui: &mut Ui, text: &str, palette: &ColimaPalette) {
    let fits = |rt: &RichText, ui: &Ui| {
        egui::WidgetText::from(rt.clone())
            .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body)
            .size()
            .x
            <= ui.available_width()
    };
    let large = caption_text(text, palette.text_secondary).size(14.0).extra_letter_spacing(1.1);
    let caption = if fits(&large, ui) {
        large
    } else {
        caption_text(text, palette.text_secondary).size(12.0).extra_letter_spacing(0.4)
    };
    ui.add(egui::Label::new(caption).truncate());
}

fn hardware_tile(ui: &mut Ui, palette: &ColimaPalette, title: &str, value: &str, mono: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TILE_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(ColimaMetrics::TILE_RADIUS), palette.surface_inset);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(13.0, 0.0)))
            .layout(Layout::top_down(Align::LEFT).with_main_align(Align::Center).with_main_justify(true)),
    );
    child.spacing_mut().item_spacing.y = 7.0;
    child.vertical(|ui| {
        ui.add_space(34.0);
        tile_caption(ui, title, palette);
        let text = RichText::new(value).size(16.0).color(palette.text_primary);
        ui.label(if mono { text.size(14.0).family(mono_semibold_family()) } else { text });
    });
}

fn endpoint_row(ui: &mut Ui, palette: &ColimaPalette, label: &str, value: &str, copy: Option<&str>) {
    Frame::new()
        .fill(palette.surface_inset)
        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
        .inner_margin(Margin { left: 16, right: 16, top: 17, bottom: 17 })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    if copy.is_some() {
                        // Leave room for the Copy button so long values wrap instead of running under it.
                        ui.set_max_width(ui.available_width() - 62.0);
                    }
                    tile_caption(ui, label, palette);
                    // A value copied as shown is the one users act on, so the mockup emphasizes it.
                    let value_text = if copy == Some(value) {
                        RichText::new(value).size(14.0).family(mono_semibold_family())
                    } else {
                        RichText::new(value).monospace().size(13.0)
                    };
                    ui.add(egui::Label::new(value_text.color(palette.text_primary)).wrap());
                });
                if let Some(text) = copy {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        copy_button(ui, palette, ("endpoint_copy", label, value), "Copy", text);
                    });
                }
            });
        });
}

fn poll_pending_config_io(
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
) {
    let completed = ui_state
        .pending_config_io
        .lock()
        .expect("pending config io")
        .take();
    if let Some(ev) = completed {
        match ev {
            ConfigIoResult::Loaded {
                profile: loaded_for,
                result,
            } => {
                if loaded_for == profile.name {
                    ui_state.is_loading_config = false;
                    let draft = profile_store.state().config_drafts.get(&profile.name).cloned();
                    match result {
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
            }
            ConfigIoResult::Saved {
                profile: saved_for,
                result,
            } => {
                ui_state.is_saving_config = false;
                if saved_for == profile.name {
                    match result {
                        Ok(()) => {
                            ui_state.loaded_text = ui_state.yaml_text.clone();
                            profile_store.state().config_drafts.remove(&profile.name);
                            ui_state.show_restart_banner = true;
                            ui_state.load_error = None;
                        }
                        Err(err) => {
                            ui_state.load_error = Some(format!("Failed to save colima.yaml: {err}"));
                        }
                    }
                }
            }
        }
    }
}

fn render_config_tab(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
    rt: &tokio::runtime::Handle,
) {
    poll_pending_config_io(profile, profile_store, ui_state);

    if ui_state.loaded_config_profile.as_deref() != Some(profile.name.as_str()) {
        ui_state.loaded_config_profile = Some(profile.name.clone());
        ui_state.show_restart_banner = false;
        trigger_config_reload(ui.ctx(), profile, profile_store, ui_state, rt);
    }

    let has_unsaved = ui_state.yaml_text != ui_state.loaded_text;
    let config_path = profile_store
        .config_file_path(&profile.name)
        .to_string_lossy()
        .into_owned();
    let is_in_flight = profile_store.state().is_in_flight(&profile.name);

    Frame::new().inner_margin(TAB_MARGIN).show(ui, |ui| {
        if ui_state.show_restart_banner {
            colima_card(ui, palette, 20, None, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            RichText::new("Configuration saved")
                                .size(16.0)
                                .family(Weight::SemiBold.family())
                                .color(palette.text_primary),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Restart '{}' to apply changes written to colima.yaml.",
                                profile.name
                            ))
                            .size(13.0)
                            .color(palette.text_secondary),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if profile.is_running()
                            && !is_in_flight
                            && primary_button_enabled(ui, palette, "Restart Profile", true).clicked()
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
            ui.add_space(18.0);
        }

        if let Some(err) = ui_state.load_error.clone() {
            if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                ui_state.load_error = None;
            }
            ui.add_space(18.0);
        }

        // Actions sit on the canvas, where the shared buttons have their designed contrast.
        tab_toolbar(ui, |ui| {
            let save_enabled = !ui_state.is_loading_config && !ui_state.is_saving_config && has_unsaved;
            if primary_button_enabled(ui, palette, "Save", save_enabled).clicked() {
                ui_state.is_saving_config = true;
                let store = Arc::clone(profile_store);
                let pname = profile.name.clone();
                let text = ui_state.yaml_text.clone();
                let pending = Arc::clone(&ui_state.pending_config_io);
                let ctx = ui.ctx().clone();
                rt.spawn(async move {
                    let res = store.write_config(&text, &pname).await.map_err(|e| e.to_string());
                    *pending.lock().expect("pending config io") = Some(ConfigIoResult::Saved {
                        profile: pname,
                        result: res,
                    });
                    ctx.request_repaint();
                });
            }

            if secondary_button_enabled(
                ui,
                palette,
                "Reload",
                !ui_state.is_loading_config && !ui_state.is_saving_config,
            )
            .clicked()
            {
                profile_store.state().config_drafts.remove(&profile.name);
                trigger_config_reload(ui.ctx(), profile, profile_store, ui_state, rt);
            }

            copy_button(ui, palette, "copy_config_path", "Copy path", &config_path);

            if ui_state.is_loading_config || ui_state.is_saving_config {
                ui.spinner();
            } else if has_unsaved {
                meta_chip(ui, palette, "Unsaved", false, Some(palette.warning_dot));
            }
        });

        console_card(ui, palette, "colima.yaml", &config_path, false, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                let resp = ui.add_sized(
                    ui.available_size(),
                    TextEdit::multiline(&mut ui_state.yaml_text)
                        .font(egui::FontId::new(13.5, mono_semibold_family()))
                        .text_color(palette.console_body_text)
                        .frame(Frame::NONE)
                        .code_editor(),
                );
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "colima.yaml")
                });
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
    ctx: &egui::Context,
    profile: &ColimaProfile,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ProfileDetailUiState,
    rt: &tokio::runtime::Handle,
) {
    ui_state.is_loading_config = true;
    ui_state.load_error = None;
    let store = Arc::clone(profile_store);
    let pname = profile.name.clone();
    let pending = Arc::clone(&ui_state.pending_config_io);
    let ctx_clone = ctx.clone();
    rt.spawn(async move {
        let res = store.read_config(&pname).await.map_err(|e| e.to_string());
        *pending.lock().expect("pending config io") = Some(ConfigIoResult::Loaded {
            profile: pname,
            result: res,
        });
        ctx_clone.request_repaint();
    });
}

fn render_logs_tab(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    lines: &[String],
    is_in_flight: bool,
    profile_store: &Arc<ProfileStore>,
) {
    Frame::new().inner_margin(TAB_MARGIN).show(ui, |ui| {
        tab_toolbar(ui, |ui| {
            if secondary_button_enabled(ui, palette, "Clear", !lines.is_empty()).clicked() {
                profile_store.clear_logs(&profile.name);
            }
            if !lines.is_empty() {
                let joined = lines.join("\n");
                copy_button(ui, palette, ("profile_logs_copy", &profile.name), "Copy", &joined);
            } else {
                secondary_button_enabled(ui, palette, "Copy", false);
            }
            if is_in_flight && destructive_button_enabled(ui, palette, "Cancel", false, true).clicked() {
                profile_store.cancel_action(&profile.name);
            }
        });

        let subtitle = format!("colima · {} ({} lines)", profile.name, lines.len());
        console_card(ui, palette, "Console Activity", &subtitle, is_in_flight, |ui| {
            ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink(false)
                .show(ui, |ui| {
                    // Rows as tall as their text, 8px apart, like the Overview console.
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.spacing_mut().interact_size.y = 0.0;
                    if lines.is_empty() {
                        console_line_text(ui, palette, "No output yet.");
                        ui.label(
                            RichText::new(format!(
                                "Start or restart '{}' to stream live VM provisioning output.",
                                profile.name
                            ))
                            .monospace()
                            .size(13.0)
                            .color(palette.console_muted_text),
                        );
                    } else {
                        for (idx, line) in lines.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                ui.label(
                                    RichText::new(format!("{:>3}", idx + 1))
                                        .monospace()
                                        .size(13.0)
                                        .color(palette.console_line_number),
                                );
                                console_line_text(ui, palette, line);
                            });
                        }
                    }
                });
        });
    });
}

/// Config/Logs page inset: the Overview's side margins; the header already spaced the top.
const TAB_MARGIN: Margin = Margin { left: 34, right: 32, top: 0, bottom: 32 };

/// Right-aligned row of tab actions above the console card.
fn tab_toolbar(ui: &mut Ui, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(BUTTON_HEIGHT);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            actions(ui);
        });
    });
    ui.add_space(18.0);
}

/// Dark console card in the Overview's "Console Activity" style, filling the rest of the tab.
fn console_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    subtitle: &str,
    is_streaming: bool,
    add_contents: impl FnOnce(&mut Ui),
) {
    Frame::new()
        .fill(palette.console_background)
        .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
        .inner_margin(Margin::same(26))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for c in CONSOLE_DOTS {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 5.0, c);
                }
                ui.add_space(9.0);
                ui.label(
                    RichText::new(title)
                        .size(18.0)
                        .family(Weight::SemiBold.family())
                        .color(palette.console_title_text),
                );
                ui.add_space(8.0);
                if is_streaming {
                    status_pill(ui, "LIVE", palette.running_text, palette.running_fill, palette.running_fill);
                    ui.add_space(8.0);
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(subtitle).monospace().size(13.0).color(palette.console_info_text),
                    )
                    .truncate(),
                )
                .on_hover_text(subtitle);
            });
            ui.add_space(16.0);
            add_contents(ui);
        });
}
