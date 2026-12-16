use std::sync::{Arc, Mutex};

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Ui, Vec2,
};

use crate::core::format::format_bytes_binary;
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::profile::{ColimaProfile, ColimaStatus};
use crate::models::profile_create::HostCapabilities;
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::heading_text;
use crate::ui::components::{
    colima_card, compact_secondary_button,
    console_copy_button, console_line_text, copy_button, destructive_button_enabled,
    launchpad_tile, meta_chip, notice_banner, primary_button_enabled, primary_icon_button,
    profile_status_badge, resource_gauge_card, secondary_button_enabled, secondary_icon_button,
    section_header, segmented_control, status_pill, NoticeKind, StatBadge, UiIcon, BUTTON_HEIGHT,
    CONSOLE_DOTS,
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
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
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

    let (is_in_flight, status, log_lines, mut selected_tab, docker_contexts, cached_running_len) = {
        let st = profile_store.state();
        (
            st.is_in_flight(&profile.name),
            st.status_by_profile.get(&profile.name).cloned(),
            st.logs_by_profile
                .get(&profile.name)
                .cloned()
                .unwrap_or_default(),
            st.selected_profile_tab,
            st.docker_contexts.clone(),
            st.running_containers_by_profile.get(&profile.name).map(|v| v.len()),
        )
    };
    let ctx_name = profile.docker_context_name();
    let is_active_context = docker_contexts.iter().any(|c| c.current && c.name == ctx_name);
    let has_docker_contexts = !docker_contexts.is_empty();

    let (running_containers_count, total_containers_count) = {
        let ctr = container_store.state();
        if ctr.active_profile_name.as_deref() == Some(profile.name.as_str()) && ctr.has_loaded_once
        {
            (Some(ctr.running_containers().len()), Some(ctr.containers.len()))
        } else {
            (cached_running_len, None)
        }
    };
    let images_count = {
        let img = image_store.state();
        if img.active_profile_name.as_deref() == Some(profile.name.as_str()) && img.has_loaded_once
        {
            Some(img.images.len())
        } else {
            None
        }
    };

    ui.spacing_mut().item_spacing.y = 0.0;
    let page_margin = Margin { left: 34, right: 32, top: 24, bottom: 0 };
    Frame::new().inner_margin(page_margin).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            // Arch and context repeat the overview cards; drop them before they run under the actions.
            let roomy = ui.available_width() >= 900.0;
            ui.spacing_mut().item_spacing.x = 12.0;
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
                && roomy
            {
                meta_chip(ui, palette, arch, true, None);
            }
            if roomy {
                meta_chip(
                    ui,
                    palette,
                    &format!("context: {ctx_name}"),
                    true,
                    if is_active_context {
                        Some(palette.running_dot)
                    } else {
                        None
                    },
                );
            }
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
                    if secondary_icon_button(ui, palette, UiIcon::Stop, "Stop", !is_in_flight).clicked() {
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

        ui.add_space(18.0);
        if segmented_control(ui, palette, &ProfileTab::ALL, &mut selected_tab, |t| t.title()) {
            profile_store.state().selected_profile_tab = selected_tab;
        }
        ui.add_space(18.0);
    });

    match selected_tab {
        ProfileTab::Overview => render_overview_tab(
            ui,
            palette,
            profile,
            status.as_ref(),
            &log_lines,
            is_in_flight,
            is_active_context,
            has_docker_contexts,
            running_containers_count,
            total_containers_count,
            images_count,
            profile_store,
            host,
            rt,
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
    is_active_context: bool,
    has_docker_contexts: bool,
    running_containers_count: Option<usize>,
    total_containers_count: Option<usize>,
    images_count: Option<usize>,
    profile_store: &Arc<ProfileStore>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) {
    let is_running = profile.is_running();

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
    let ctx_name = profile.docker_context_name();

    ScrollArea::vertical().show(ui, |ui| {
        let margin = Margin { left: 34, right: 32, top: 0, bottom: 28 };
        Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(18.0, 0.0);

            // Row 1: 4 State-Aware KPI Cards
            ui.columns(4, |cols| {
                let cpu_sub = if is_running {
                    format!("of {} host cores", host.cpu_count)
                } else {
                    format!("allocated of {} cores", host.cpu_count)
                };
                resource_gauge_card(
                    &mut cols[0],
                    palette,
                    "CPU",
                    &cpu_value,
                    &cpu_sub,
                    cpu_badge.as_deref().map_or(StatBadge::None, |b| {
                        StatBadge::Pill(b, if is_running { Some(palette.accent) } else { None })
                    }),
                    cpu_fraction,
                    is_running,
                );

                let mem_sub = if is_running {
                    format!("of {} GB host RAM", host.memory_gb)
                } else {
                    format!("allocated of {} GB", host.memory_gb)
                };
                resource_gauge_card(
                    &mut cols[1],
                    palette,
                    "Memory",
                    &mem_value,
                    &mem_sub,
                    mem_badge.as_deref().map_or(StatBadge::None, |b| {
                        StatBadge::Pill(b, if is_running { Some(palette.accent) } else { None })
                    }),
                    mem_fraction,
                    is_running,
                );

                resource_gauge_card(
                    &mut cols[2],
                    palette,
                    "Storage",
                    &disk_value,
                    "Dynamic virtual disk",
                    StatBadge::Icon(UiIcon::Drive),
                    None,
                    is_running,
                );

                let engine_sub = if is_running {
                    match (running_containers_count, images_count) {
                        (Some(r), Some(i)) => format!("{r} running · {i} images"),
                        (Some(r), None) => format!("{r} running containers"),
                        _ if k8s_enabled => "Kubernetes active".to_string(),
                        _ => "Container runtime".to_string(),
                    }
                } else if k8s_enabled {
                    "Kubernetes enabled".to_string()
                } else {
                    "Container runtime".to_string()
                };
                let engine_badge = if k8s_enabled {
                    StatBadge::Pill(
                        "K8s",
                        if is_running {
                            Some(palette.running_dot)
                        } else {
                            None
                        },
                    )
                } else {
                    StatBadge::Pill(&driver_name, None)
                };
                resource_gauge_card(
                    &mut cols[3],
                    palette,
                    "Runtime",
                    runtime_value,
                    &engine_sub,
                    engine_badge,
                    None,
                    is_running,
                );
            });

            ui.add_space(18.0);
            // Row 2: Asymmetric 2-Column Bento Grid (Quick Launchpad + Environment & CLI Endpoints)
            let total_w = ui.available_width();
            let gap = 18.0;
            let left_w = ((total_w - gap) * 0.36).clamp(280.0, 390.0);
            let right_w = (total_w - gap - left_w).max(320.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;

                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        colima_card(ui, palette, 22, None, |ui| {
                            ui.set_min_size(Vec2::new(ui.available_width(), 242.0));
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.spacing_mut().interact_size.y = 0.0;
                            section_header(ui, palette, "Quick Launchpad", |_| {});
                            ui.add_space(14.0);

                            let disabled_tip = Some("Start the VM to use this action");
                            let shell_sub = if is_running {
                                "SSH in Terminal"
                            } else {
                                "Terminal SSH"
                            };
                            let containers_sub = if is_running {
                                match (running_containers_count, total_containers_count) {
                                    (Some(r), Some(t)) => format!("{r} running · {t} total"),
                                    (Some(r), None) => format!("{r} running"),
                                    _ => "Stacks & logs".to_string(),
                                }
                            } else {
                                "Stacks & logs".to_string()
                            };
                            let images_sub = if is_running {
                                match images_count {
                                    Some(i) => format!("{i} local images"),
                                    None => "Layers & pull".to_string(),
                                }
                            } else {
                                "Layers & pull".to_string()
                            };

                            tile_grid(ui, |tiles| {
                                if launchpad_tile(
                                    &mut tiles[0],
                                    palette,
                                    UiIcon::Terminal,
                                    "Open Shell",
                                    shell_sub,
                                    is_running,
                                    disabled_tip,
                                )
                                .clicked()
                                {
                                    profile_store.open_shell(&profile.name);
                                }
                                if launchpad_tile(
                                    &mut tiles[1],
                                    palette,
                                    UiIcon::Cube,
                                    "Containers",
                                    &containers_sub,
                                    is_running,
                                    disabled_tip,
                                )
                                .clicked()
                                {
                                    profile_store.state().sidebar_selection =
                                        Some(SidebarSelection::Containers(profile.name.clone()));
                                }
                            });
                            ui.add_space(12.0);
                            tile_grid(ui, |tiles| {
                                if launchpad_tile(
                                    &mut tiles[0],
                                    palette,
                                    UiIcon::Layers,
                                    "Images",
                                    &images_sub,
                                    is_running,
                                    disabled_tip,
                                )
                                .clicked()
                                {
                                    profile_store.state().sidebar_selection =
                                        Some(SidebarSelection::Images(profile.name.clone()));
                                }
                                if launchpad_tile(
                                    &mut tiles[1],
                                    palette,
                                    UiIcon::Sliders,
                                    "Config",
                                    "Edit colima.yaml",
                                    true,
                                    None,
                                )
                                .clicked()
                                {
                                    profile_store.state().selected_profile_tab = ProfileTab::Config;
                                }
                            });
                        });
                    },
                );

                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        colima_card(ui, palette, 22, None, |ui| {
                            ui.set_min_size(Vec2::new(ui.available_width(), 242.0));
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.spacing_mut().interact_size.y = 0.0;
                            section_header(ui, palette, "Environment & CLI Endpoints", |ui| {
                                if is_active_context {
                                    meta_chip(
                                        ui,
                                        palette,
                                        "Active context",
                                        false,
                                        Some(palette.running_dot),
                                    );
                                } else if has_docker_contexts && runtime_value == "docker" {
                                    ui.spacing_mut().button_padding = Vec2::new(12.0, 4.0);
                                    if compact_secondary_button(
                                        ui,
                                        palette,
                                        "Use Context",
                                        !is_in_flight,
                                    )
                                    .clicked()
                                    {
                                        let store = Arc::clone(profile_store);
                                        let target = ctx_name.clone();
                                        rt.spawn(async move {
                                            store.select_docker_context(&target).await
                                        });
                                    }
                                }
                            });
                            ui.add_space(14.0);

                            // Top 4-column compact virtualization strip
                            ui.scope(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.columns(4, |cols| {
                                    mini_spec_tile(
                                        &mut cols[0],
                                        palette,
                                        "HYPERVISOR",
                                        &driver_name,
                                        false,
                                        palette.text_primary,
                                    );
                                    mini_spec_tile(
                                        &mut cols[1],
                                        palette,
                                        "ARCH",
                                        arch_value,
                                        true,
                                        palette.text_primary,
                                    );
                                    mini_spec_tile(
                                        &mut cols[2],
                                        palette,
                                        "FILESYSTEM",
                                        status
                                            .and_then(|s| s.mount_type.as_deref())
                                            .unwrap_or("—"),
                                        false,
                                        palette.text_primary,
                                    );
                                    mini_spec_tile(
                                        &mut cols[3],
                                        palette,
                                        "KUBERNETES",
                                        if k8s_enabled { "Enabled" } else { "Disabled" },
                                        false,
                                        if k8s_enabled {
                                            palette.running_text
                                        } else {
                                            palette.text_secondary
                                        },
                                    );
                                });
                            });
                            ui.add_space(12.0);

                            // Grouped key-value endpoint table
                            // Copying the socket gives the shell export that points docker at it.
                            let socket_copy = if status
                                .and_then(|s| s.docker_socket.as_deref())
                                .is_some_and(|s| !s.is_empty())
                            {
                                format!("export DOCKER_HOST=\"unix://{}\"", expand_home(&socket_path))
                            } else {
                                socket_path.clone()
                            };
                            // (label, shown value, copied text)
                            let mut endpoints: Vec<(&'static str, String, String)> = vec![
                                ("DOCKER CONTEXT", ctx_name.clone(), ctx_name.clone()),
                                ("DOCKER SOCKET", socket_path.clone(), socket_copy),
                            ];
                            if let Some(addr) = status
                                .and_then(|s| s.address.as_deref())
                                .or(profile.address.as_deref())
                                && !addr.is_empty()
                            {
                                endpoints.push(("VM IP ADDRESS", addr.to_string(), addr.to_string()));
                            }
                            if let Some(csock) = status.and_then(|s| s.containerd_socket.as_deref())
                                && !csock.is_empty()
                            {
                                let path = display_socket_path(csock);
                                endpoints.push(("CONTAINERD", path.clone(), path));
                            }

                            Frame::new()
                                .fill(palette.surface_inset)
                                .stroke(Stroke::new(1.0, palette.border))
                                .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
                                .inner_margin(Margin::symmetric(14, 4))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    for (idx, (label, value, copy)) in endpoints.iter().enumerate() {
                                        if idx > 0 {
                                            let (line, _) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 1.0),
                                                Sense::hover(),
                                            );
                                            ui.painter().rect_filled(
                                                line,
                                                CornerRadius::ZERO,
                                                palette.border,
                                            );
                                        }
                                        endpoint_kv_row(ui, palette, label, value, copy);
                                    }
                                });
                        });
                    },
                );
            });

            ui.add_space(18.0);
            // Row 3: Console Activity card
            let visible_console_lines: Vec<String> = if log_lines.is_empty() {
                vec![
                    format!("$ colima status -p {}", profile.name),
                    format!(
                        "INFO Profile '{}' is {} ({}, {}, {}).",
                        profile.name,
                        profile.status.as_str().to_ascii_lowercase(),
                        runtime_value,
                        cpu_value,
                        mem_value
                    ),
                ]
            } else {
                let start = log_lines.len().saturating_sub(3);
                log_lines[start..].to_vec()
            };
            let copy_console_text = visible_console_lines.join("\n");

            Frame::new()
                .fill(palette.console_background)
                .stroke(Stroke::new(1.0, palette.console_border))
                .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
                .inner_margin(Margin { left: 22, right: 24, top: 18, bottom: 18 })
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(ui.available_width(), 92.0));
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
                                .size(17.0)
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
                            ui.spacing_mut().item_spacing.x = 12.0;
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
                            console_copy_button(
                                ui,
                                palette,
                                ("overview_console_copy", &profile.name),
                                "Copy",
                                &copy_console_text,
                            );
                        });
                    });
                    ui.add_space(12.0);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for line in &visible_console_lines {
                        console_line_text(ui, palette, line);
                    }
                });
        });
    });
}

/// Two equal tiles with a 12px gap.
fn tile_grid(ui: &mut Ui, add: impl FnOnce(&mut [Ui])) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.columns(2, add);
    });
}

/// Compact 54px virtualization spec tile inside `Environment & CLI Endpoints`.
fn mini_spec_tile(
    ui: &mut Ui,
    palette: &ColimaPalette,
    label: &str,
    value: &str,
    mono: bool,
    value_color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same(ColimaMetrics::TILE_RADIUS);
    painter.rect_filled(rect, radius, palette.surface_inset);
    painter.rect_stroke(rect, radius, Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(12.0, 6.0)))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(label)
                            .size(12.0)
                            .extra_letter_spacing(0.5)
                            .color(palette.text_muted),
                    )
                    .truncate()
                    .selectable(false),
                );
                let val_rt = if mono {
                    RichText::new(value)
                        .size(13.5)
                        .family(mono_semibold_family())
                        .color(value_color)
                } else {
                    RichText::new(value)
                        .size(13.5)
                        .family(Weight::SemiBold.family())
                        .color(value_color)
                };
                ui.add(egui::Label::new(val_rt).truncate());
            });
        },
    );
}

/// Single-line aligned endpoint key-value row with a trailing Copy button.
fn endpoint_kv_row(ui: &mut Ui, palette: &ColimaPalette, label: &str, value: &str, copy: &str) {
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.allocate_ui_with_layout(
            Vec2::new(132.0, 36.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(label)
                            .size(12.0)
                            .family(Weight::Medium.family())
                            .extra_letter_spacing(0.6)
                            .color(palette.text_secondary),
                    )
                    .selectable(false),
                );
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            copy_button(ui, palette, ("endpoint_copy", label, value), "Copy", copy);
            let val_w = (ui.available_width() - 8.0).max(80.0);
            ui.allocate_ui_with_layout(
                Vec2::new(val_w, 36.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(value)
                                .size(13.0)
                                .family(mono_semibold_family())
                                .color(palette.text_primary),
                        )
                        .truncate(),
                    )
                    .on_hover_text(value);
                },
            );
        });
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
