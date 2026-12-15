use std::collections::HashSet;
use std::sync::Arc;

use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Panel, Popup, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::core::format::format_bytes_binary;
use crate::core::theme::{ColimaMetrics, ColimaPalette, Weight};
use crate::models::container::Container;
use crate::models::profile::ColimaProfile;
use crate::stores::container_store::{ContainerFilter, ContainerGroup, ContainerStore};
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::{
    caption_text, colima_card, compact_icon_button, compact_primary_button,
    compact_secondary_button, console_action_button, console_copy_button, console_line_text,
    container_state_badge, destructive_button_enabled, destructive_icon_button, empty_state,
    heading_text, icon_button, meta_chip, notice_banner, primary_button, primary_button_enabled,
    search_input, secondary_button, secondary_button_enabled, section_header, segmented_control,
    sparkline_chart_card, stat_card, styled_checkbox, terminal_header, NoticeKind, UiIcon,
    BUTTON_HEIGHT,
};
use crate::ui::sheets::{ActiveModal, DestructiveActionKind, DestructiveConfirmation};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContainerInspectorTab {
    #[default]
    Logs,
    Stats,
    Inspect,
    Exec,
}

impl ContainerInspectorTab {
    pub const ALL: [Self; 4] = [Self::Logs, Self::Stats, Self::Inspect, Self::Exec];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Logs => "Logs",
            Self::Stats => "Stats",
            Self::Inspect => "Inspect",
            Self::Exec => "Exec",
        }
    }
}

#[derive(Default)]
pub struct ContainersUiState {
    pub inspector_tab: ContainerInspectorTab,
    pub collapsed_group_ids: HashSet<String>,
    pub show_prune_notice: bool,
    pub last_prune_notice_seen: Option<String>,
    pub log_search_text: String,
    pub revealed_env_ids: HashSet<String>,
    pub last_profile_id: Option<String>,
    pub last_profile_running: Option<bool>,
    pub last_stream_key: Option<(String, ContainerInspectorTab)>,
    pub last_inspect_id: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn render_containers_view(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    container_store: &Arc<ContainerStore>,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ContainersUiState,
    active_modal: &mut Option<ActiveModal>,
    on_open_images: impl FnOnce(),
    rt: &tokio::runtime::Handle,
) {
    let profile_changed = ui_state.last_profile_id.as_deref() != Some(profile.name.as_str())
        || ui_state.last_profile_running != Some(profile.is_running());

    if profile_changed {
        ui_state.last_profile_id = Some(profile.name.clone());
        ui_state.last_profile_running = Some(profile.is_running());
        ui_state.collapsed_group_ids.clear();
        if profile.is_running() {
            container_store.start_polling(rt);
        } else {
            container_store.stop_polling();
            container_store.stop_log_stream();
        }
    }

    if !profile.is_running() {
        let is_in_flight = profile_store.state().is_in_flight(&profile.name);
        empty_state(
            ui,
            palette,
            UiIcon::Monitor,
            "Start profile to manage containers",
            &format!(
                "Profile '{}' is currently {}.",
                profile.name,
                profile.status.as_str().to_ascii_lowercase()
            ),
            palette.accent,
            |ui| {
                if is_in_flight {
                    ui.spinner();
                    ui.label(format!("Starting {}…", profile.name));
                } else if primary_button(ui, palette, "Start VM").clicked() {
                    let store = Arc::clone(profile_store);
                    let pname = profile.name.clone();
                    rt.spawn(async move { store.start(&pname).await });
                }
            },
        );
        return;
    }

    let (
        containers,
        filtered_containers,
        groups,
        running_containers,
        selected_ids,
        in_flight_ids,
        stats_by_id,
        inspected_id,
        last_error,
        last_prune_notice,
        is_loading,
        has_loaded_once,
        search_text,
        filter,
    ) = {
        let st = container_store.state();
        (
            st.containers.clone(),
            st.filtered_containers(),
            st.grouped_containers(),
            st.running_containers(),
            st.selected_ids.clone(),
            st.in_flight_ids.clone(),
            st.stats_by_id.clone(),
            st.inspected_container_id.clone(),
            st.last_error.clone(),
            st.last_prune_notice.clone(),
            st.is_loading,
            st.has_loaded_once,
            st.search_text.clone(),
            st.filter,
        )
    };

    if ui_state.last_prune_notice_seen != last_prune_notice {
        ui_state.last_prune_notice_seen = last_prune_notice.clone();
        ui_state.show_prune_notice = last_prune_notice.is_some();
    }

    let inspected_container = inspected_id
        .as_deref()
        .and_then(|id| containers.iter().find(|c| c.id == id))
        .cloned();
    let is_compact = inspected_container.is_some();

    let total_cpu: f64 = running_containers
        .iter()
        .map(|c| stats_by_id.get(&c.id).map(|s| s.cpu_percent).unwrap_or(0.0))
        .sum();
    let total_mem: i64 = running_containers
        .iter()
        .map(|c| stats_by_id.get(&c.id).map(|s| s.mem_usage_bytes).unwrap_or(0))
        .sum();

    let running_n = running_containers.len();
    let inactive_n = containers.len().saturating_sub(running_n);

    // Page layout follows the Overview page (design-system/colima-ui/pages/overview-mockup.png).
    ui.spacing_mut().item_spacing.y = 0.0;
    let page_margin = Margin { left: 34, right: 32, top: 33, bottom: 0 };
    Frame::new().inner_margin(page_margin).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.spacing_mut().button_padding = Vec2::new(20.0, 6.0);
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(heading_text("Containers").size(28.0).color(palette.text_primary));
            meta_chip(ui, palette, &profile.name, true, None);
            if !containers.is_empty() {
                meta_chip(
                    ui,
                    palette,
                    &format!("{running_n} running"),
                    true,
                    if running_n > 0 {
                        Some(palette.running_dot)
                    } else {
                        None
                    },
                );
                if inactive_n > 0 {
                    meta_chip(ui, palette, &format!("{inactive_n} stopped"), true, None);
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if secondary_button_enabled(ui, palette, "Refresh", !is_loading).clicked() {
                    let store = Arc::clone(container_store);
                    rt.spawn(async move {
                        store.refresh(false).await;
                        store.refresh_stats().await;
                    });
                }
                if is_loading {
                    ui.spinner();
                }
                if secondary_button(ui, palette, "Prune").clicked() {
                    *active_modal = Some(ActiveModal::ConfirmDestructive(
                        DestructiveConfirmation::standard(
                            "Prune stopped containers?",
                            format!(
                                "This removes all stopped containers on profile '{}'. Running containers and volumes are untouched.",
                                profile.name
                            ),
                            "Prune",
                            DestructiveActionKind::PruneContainers,
                        ),
                    ));
                }
                if !selected_ids.is_empty() {
                    let count = selected_ids.len();
                    if destructive_button_enabled(
                        ui,
                        palette,
                        &format!("Remove ({count})"),
                        true,
                        true,
                    )
                    .clicked()
                    {
                        let confirmation = if count > 5 {
                            DestructiveConfirmation::strong(
                                format!("Remove {count} selected containers?"),
                                format!(
                                    "Removing more than 5 containers requires typing the profile name '{}'. Running containers will be force-removed.",
                                    profile.name
                                ),
                                profile.name.clone(),
                                format!("Remove {count}"),
                                DestructiveActionKind::BulkRemoveSelectedContainers,
                            )
                        } else {
                            DestructiveConfirmation::standard(
                                format!("Remove {count} selected container(s)?"),
                                "Selected containers will be permanently removed (running containers will be force-removed).",
                                format!("Remove {count}"),
                                DestructiveActionKind::BulkRemoveSelectedContainers,
                            )
                        };
                        *active_modal = Some(ActiveModal::ConfirmDestructive(confirmation));
                    }
                    let has_running_selected = containers.iter().any(|c| {
                        selected_ids.contains(&c.id) && (c.is_running() || c.is_paused())
                    });
                    if secondary_button_enabled(
                        ui,
                        palette,
                        &format!("Stop ({count})"),
                        has_running_selected,
                    )
                    .clicked()
                    {
                        let store = Arc::clone(container_store);
                        rt.spawn(async move { store.stop_selected().await });
                    }
                }
            });
        });

        // Filter toolbar + right-aligned telemetry summary
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if !filtered_containers.is_empty() {
                    let visible_ids: HashSet<String> =
                        filtered_containers.iter().map(|c| c.id.clone()).collect();
                    let all_selected = visible_ids.is_subset(&selected_ids);
                    let label = if all_selected {
                        "Deselect all"
                    } else {
                        "Select all"
                    };
                    if secondary_button(ui, palette, label).clicked() {
                        let mut st = container_store.state();
                        if all_selected {
                            st.selected_ids.retain(|id| !visible_ids.contains(id));
                        } else {
                            st.selected_ids.extend(visible_ids);
                        }
                    }
                }
                if running_n > 0 {
                    if total_mem > 0 {
                        meta_chip(
                            ui,
                            palette,
                            &format!("Mem {}", format_bytes_binary(total_mem)),
                            true,
                            Some(palette.memory_tint),
                        );
                    }
                    meta_chip(
                        ui,
                        palette,
                        &format!("CPU {total_cpu:.1}%"),
                        true,
                        Some(palette.accent_cyan),
                    );
                }

                let rem_w = ui.available_width().max(80.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(rem_w, BUTTON_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let mut filter_mut = filter;
                        if segmented_control(
                            ui,
                            palette,
                            &ContainerFilter::ALL,
                            &mut filter_mut,
                            |f| f.label(),
                        ) {
                            container_store.state().filter = filter_mut;
                        }

                        let mut search_mut = search_text.clone();
                        let search_w = if is_compact { 190.0 } else { 240.0 };
                        if search_input(ui, palette, &mut search_mut, "Filter containers…", search_w, false).1
                        {
                            container_store.state().search_text = search_mut;
                        }
                    },
                );
            });
        });

        if let Some(err) = last_error {
            ui.add_space(14.0);
            if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                container_store.dismiss_error();
            }
        }

        if ui_state.show_prune_notice
            && let Some(notice) = last_prune_notice
        {
            ui.add_space(14.0);
            if notice_banner(ui, palette, NoticeKind::Success, &notice, false) {
                ui_state.show_prune_notice = false;
            }
        }
        ui.add_space(20.0);
    });

    // Split workspace: right inspector + main list
    if let Some(inspected) = inspected_container {
        Panel::right("container_inspector_panel")
            .frame(Frame::new().inner_margin(Margin { left: 18, right: 32, top: 0, bottom: 32 }))
            .show_separator_line(false)
            .resizable(true)
            .default_size(400.0)
            .size_range(340.0..=560.0)
            .show(ui, |ui| {
                colima_card(ui, palette, 22, None, |ui| {
                    ui.set_min_size(ui.available_size());
                    render_container_inspector(
                        ui,
                        palette,
                        &inspected,
                        container_store,
                        ui_state,
                        rt,
                    );
                });
            });
    } else {
        ui_state.last_stream_key = None;
    }

    if containers.is_empty() {
        if is_loading && !has_loaded_once {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.spinner();
                ui.add_space(8.0);
                ui.label("Loading containers…");
            });
        } else {
            empty_state(
                ui,
                palette,
                UiIcon::Cube,
                "No containers yet",
                "Pull an image and launch a container to monitor logs, CPU/memory metrics, and ports.",
                palette.accent,
                |ui| {
                    if primary_button(ui, palette, "Pull image").clicked() {
                        on_open_images();
                    }
                },
            );
        }
        return;
    }

    if groups.is_empty() {
        empty_state(
            ui,
            palette,
            UiIcon::Filter,
            "No matching containers",
            "Try adjusting your search query or status filter.",
            palette.stopped_dot,
            |ui| {
                if secondary_button(ui, palette, "Clear filters").clicked() {
                    let mut st = container_store.state();
                    st.search_text.clear();
                    st.filter = ContainerFilter::All;
                }
            },
        );
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        let right = if is_compact { 0 } else { 32 };
        Frame::new()
            .inner_margin(Margin { left: 34, right, top: 0, bottom: 32 })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                ui.spacing_mut().button_padding = Vec2::new(20.0, 6.0);
                for (idx, group) in groups.iter().enumerate() {
                    if idx > 0 {
                        ui.add_space(18.0);
                    }
                    render_container_group_card(
                        ui,
                        palette,
                        profile,
                        group,
                        is_compact,
                        &selected_ids,
                        &in_flight_ids,
                        &stats_by_id,
                        inspected_id.as_deref(),
                        container_store,
                        ui_state,
                        active_modal,
                        rt,
                    );
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn render_container_group_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    group: &ContainerGroup,
    is_compact: bool,
    selected_ids: &HashSet<String>,
    in_flight_ids: &HashSet<String>,
    stats_by_id: &std::collections::HashMap<String, crate::models::container::ContainerStats>,
    inspected_id: Option<&str>,
    container_store: &Arc<ContainerStore>,
    ui_state: &mut ContainersUiState,
    active_modal: &mut Option<ActiveModal>,
    rt: &tokio::runtime::Handle,
) {
    let is_collapsed = ui_state.collapsed_group_ids.contains(&group.id);
    let running_count = group.containers.iter().filter(|c| c.is_running()).count();
    let any_in_flight = group
        .containers
        .iter()
        .any(|c| in_flight_ids.contains(&c.id));
    let can_start_any = group.containers.iter().any(|c| !c.is_running());
    let can_stop_any = group
        .containers
        .iter()
        .any(|c| c.is_running() || c.is_paused());

    colima_card(ui, palette, 25, None, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if destructive_icon_button(
                    ui,
                    palette,
                    UiIcon::Trash,
                    &format!("Remove all containers in {}", group.title),
                    !any_in_flight,
                )
                .clicked()
                {
                    let count = group.containers.len();
                    let confirmation = if count > 5 {
                        DestructiveConfirmation::strong(
                            format!("Remove {count} containers in {}?", group.title),
                            format!(
                                "All {count} containers in '{}' will be removed (running containers will be force-removed). Type the profile name to confirm.",
                                group.title
                            ),
                            profile.name.clone(),
                            format!("Remove {count}"),
                            DestructiveActionKind::RemoveContainerGroup(group.clone()),
                        )
                    } else {
                        DestructiveConfirmation::standard(
                            format!("Remove {count} container(s) in {}?", group.title),
                            format!(
                                "All containers in '{}' will be permanently removed (running containers will be force-removed).",
                                group.title
                            ),
                            "Remove all",
                            DestructiveActionKind::RemoveContainerGroup(group.clone()),
                        )
                    };
                    *active_modal = Some(ActiveModal::ConfirmDestructive(confirmation));
                }

                if compact_secondary_button(
                    ui,
                    palette,
                    "Stop all",
                    !any_in_flight && can_stop_any,
                )
                .clicked()
                {
                    let store = Arc::clone(container_store);
                    let grp = group.clone();
                    rt.spawn(async move { store.stop_group(&grp).await });
                }

                if compact_secondary_button(
                    ui,
                    palette,
                    "Start all",
                    !any_in_flight && can_start_any,
                )
                .clicked()
                {
                    let store = Arc::clone(container_store);
                    let grp = group.clone();
                    rt.spawn(async move { store.start_group(&grp).await });
                }

                let rem_w = ui.available_width().max(80.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(rem_w, ui.available_height()),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let (icon, tip) = if is_collapsed {
                            (UiIcon::ChevronRight, "Expand group")
                        } else {
                            (UiIcon::ChevronDown, "Collapse group")
                        };
                        if icon_button(ui, palette, icon, tip, true, None).clicked() {
                            if is_collapsed {
                                ui_state.collapsed_group_ids.remove(&group.id);
                            } else {
                                ui_state.collapsed_group_ids.insert(group.id.clone());
                            }
                        }
                        ui.add(
                            egui::Label::new(
                                RichText::new(&group.title)
                                    .size(18.0)
                                    .family(Weight::SemiBold.family())
                                    .color(palette.text_primary),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&group.title);
                        meta_chip(
                            ui,
                            palette,
                            &format!("{running_count}/{} running", group.containers.len()),
                            true,
                            if running_count > 0 {
                                Some(palette.running_dot)
                            } else {
                                None
                            },
                        );
                    },
                );
            });
        });

        if !is_collapsed {
            let full_table = !is_compact && ui.available_width() >= 820.0;
            if full_table {
                ui.add_space(14.0);
                render_table_header(ui, palette);
            } else {
                ui.add_space(10.0);
            }
            for (idx, container) in group.containers.iter().enumerate() {
                if idx > 0 {
                    let (line, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(line, CornerRadius::ZERO, palette.border);
                }
                render_container_row(
                    ui,
                    palette,
                    container,
                    full_table,
                    selected_ids.contains(&container.id),
                    in_flight_ids.contains(&container.id),
                    stats_by_id.get(&container.id),
                    inspected_id == Some(container.id.as_str()),
                    container_store,
                    ui_state,
                    active_modal,
                    rt,
                );
            }
        }
    });
}

struct ContainerColumns {
    checkbox: Rect,
    container: Rect,
    ports: Option<Rect>,
    status: Option<Rect>,
    cpu: Option<Rect>,
    memory: Option<Rect>,
    actions: Rect,
}

fn compute_columns(row_rect: Rect, full_table: bool) -> ContainerColumns {
    let inner = row_rect.shrink2(Vec2::new(10.0, 0.0));
    let actions_w = 152.0;
    let actions = Rect::from_min_max(
        Pos2::new((inner.right() - actions_w).max(inner.left()), inner.top()),
        Pos2::new(inner.right(), inner.bottom()),
    );
    let checkbox_w = 22.0;
    let checkbox = Rect::from_min_max(
        Pos2::new(inner.left(), inner.top()),
        Pos2::new((inner.left() + checkbox_w).min(actions.left()), inner.bottom()),
    );
    let cont_left = checkbox.right() + 10.0;

    if !full_table {
        let container = Rect::from_min_max(
            Pos2::new(cont_left, inner.top()),
            Pos2::new((actions.left() - 12.0).max(cont_left + 40.0), inner.bottom()),
        );
        return ContainerColumns {
            checkbox,
            container,
            ports: None,
            status: None,
            cpu: None,
            memory: None,
            actions,
        };
    }

    let mem_w = 88.0;
    let memory = Rect::from_min_max(
        Pos2::new(actions.left() - 12.0 - mem_w, inner.top()),
        Pos2::new(actions.left() - 12.0, inner.bottom()),
    );
    let cpu_w = 68.0;
    let cpu = Rect::from_min_max(
        Pos2::new(memory.left() - 12.0 - cpu_w, inner.top()),
        Pos2::new(memory.left() - 12.0, inner.bottom()),
    );
    let status_w = 164.0;
    let status = Rect::from_min_max(
        Pos2::new(cpu.left() - 16.0 - status_w, inner.top()),
        Pos2::new(cpu.left() - 16.0, inner.bottom()),
    );
    let ports_w = 144.0;
    let ports = Rect::from_min_max(
        Pos2::new(status.left() - 14.0 - ports_w, inner.top()),
        Pos2::new(status.left() - 14.0, inner.bottom()),
    );
    let container = Rect::from_min_max(
        Pos2::new(cont_left, inner.top()),
        Pos2::new((ports.left() - 14.0).max(cont_left + 80.0), inner.bottom()),
    );

    ContainerColumns {
        checkbox,
        container,
        ports: Some(ports),
        status: Some(status),
        cpu: Some(cpu),
        memory: Some(memory),
        actions,
    }
}

fn render_table_header(ui: &mut Ui, palette: &ColimaPalette) {
    let (header_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let cols = compute_columns(header_rect, true);

    let draw_col = |ui: &mut Ui, rect: Rect, text: &str, layout: Layout| {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(12.0)
                        .family(Weight::Medium.family())
                        .extra_letter_spacing(0.7)
                        .color(palette.text_muted),
                )
                .selectable(false),
            );
        });
    };

    let left = Layout::left_to_right(Align::Center);
    let right = Layout::right_to_left(Align::Center);
    draw_col(ui, cols.container, "CONTAINER", left);
    if let Some(ports) = cols.ports {
        draw_col(ui, ports, "PORTS", left);
    }
    if let Some(status) = cols.status {
        draw_col(ui, status, "STATUS", left);
    }
    if let Some(cpu) = cols.cpu {
        draw_col(ui, cpu, "CPU", right);
    }
    if let Some(memory) = cols.memory {
        draw_col(ui, memory, "MEMORY", right);
    }
    draw_col(ui, cols.actions, "ACTIONS", right);

    ui.painter().line_segment(
        [
            Pos2::new(header_rect.left(), header_rect.bottom()),
            Pos2::new(header_rect.right(), header_rect.bottom()),
        ],
        Stroke::new(1.0, palette.border),
    );
}

#[derive(Clone, Copy)]
enum HealthTone {
    Healthy,
    Unhealthy,
    Starting,
}

fn parse_health_and_detail(raw_status: &str) -> (Option<(&'static str, HealthTone)>, String) {
    let trimmed = raw_status.trim();
    let lower = trimmed.to_ascii_lowercase();
    for (needle, label, tone) in [
        ("(healthy)", "healthy", HealthTone::Healthy),
        ("(unhealthy)", "unhealthy", HealthTone::Unhealthy),
        ("(health: starting)", "starting", HealthTone::Starting),
    ] {
        if let Some(pos) = lower.find(needle) {
            let mut cleaned = String::with_capacity(trimmed.len());
            cleaned.push_str(&trimmed[..pos]);
            cleaned.push_str(&trimmed[pos + needle.len()..]);
            return (Some((label, tone)), cleaned.trim().to_string());
        }
    }
    (None, trimmed.to_string())
}

fn container_state_colors(
    palette: &ColimaPalette,
    state: crate::models::container::ContainerState,
) -> (Color32, Color32) {
    use crate::models::container::ContainerState;
    match state {
        ContainerState::Running => (palette.running_dot, palette.running_text),
        ContainerState::Paused | ContainerState::Restarting => {
            (palette.warning_dot, palette.warning_text)
        }
        ContainerState::Removing | ContainerState::Dead => (palette.destructive, palette.destructive),
        ContainerState::Exited | ContainerState::Created | ContainerState::Unknown => {
            (palette.stopped_dot, palette.stopped_text)
        }
    }
}

fn render_port_chip_button(
    ui: &mut Ui,
    palette: &ColimaPalette,
    port: &crate::models::container::PublishedPort,
    running: bool,
    height: f32,
) {
    let Some(url) = port.browser_url() else {
        return;
    };
    let (fill, fg, border) = if running {
        palette.chip_colors(Some(palette.accent))
    } else {
        (palette.surface_inset, palette.text_muted, palette.border)
    };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::new(8.0, 2.0);
        ui.visuals_mut().disabled_alpha = 1.0;
        let btn = egui::Button::new(
            RichText::new(format!("{} ↗", port.label()))
                .monospace()
                .size(12.0)
                .color(fg),
        )
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
        .min_size(Vec2::new(0.0, height));
        let resp = ui
            .add_enabled(running, btn)
            .on_hover_text(&url)
            .on_disabled_hover_text(format!("Start the container to open {url}"));
        if running && resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            let _ = open::that(&url);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_container_row(
    ui: &mut Ui,
    palette: &ColimaPalette,
    container: &Container,
    full_table: bool,
    is_selected: bool,
    is_in_flight: bool,
    stats: Option<&crate::models::container::ContainerStats>,
    is_inspected: bool,
    container_store: &Arc<ContainerStore>,
    ui_state: &mut ContainersUiState,
    active_modal: &mut Option<ActiveModal>,
    rt: &tokio::runtime::Handle,
) {
    let row_hover_id = ui.make_persistent_id(("container_row_hover", &container.id));
    let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(row_hover_id).unwrap_or(false));
    let (row_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());

    if is_inspected {
        ui.painter().rect_filled(
            row_rect.shrink(1.0),
            CornerRadius::same(ColimaMetrics::TILE_RADIUS),
            palette.surface_hover,
        );
        ui.painter().rect_stroke(
            row_rect.shrink(1.0),
            CornerRadius::same(ColimaMetrics::TILE_RADIUS),
            Stroke::new(1.5, palette.accent),
            egui::StrokeKind::Inside,
        );
    } else if was_hovered {
        ui.painter().rect_filled(
            row_rect.shrink(1.0),
            CornerRadius::same(ColimaMetrics::TILE_RADIUS),
            palette.surface_hover.gamma_multiply(0.65),
        );
    }

    let cols = compute_columns(row_rect, full_table);

    // 1. Checkbox column
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(cols.checkbox)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            let mut checked = is_selected;
            let select_label = format!("Select {}", container.display_name());
            let check = styled_checkbox(ui, palette, &mut checked, "", &select_label, true);
            if check.changed() {
                let mut st = container_store.state();
                if checked {
                    st.selected_ids.insert(container.id.clone());
                } else {
                    st.selected_ids.remove(&container.id);
                }
            }
        },
    );

    // 2. Container name + image/id column
    let name = container.display_name();
    let short_id: String = container.id.chars().take(8).collect();
    let browser_ports = container.unique_browser_ports();
    let (dot_color, state_text_color) = container_state_colors(palette, container.state);
    let (health, status_detail_raw) = parse_health_and_detail(&container.status);
    let status_detail = if status_detail_raw.is_empty() {
        container.state.label().to_string()
    } else {
        status_detail_raw
    };

    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(cols.container)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if !full_table {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.0, dot_color);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let reserve_port = if !full_table && !browser_ports.is_empty() {
                        84.0
                    } else {
                        0.0
                    };
                    let name_w = (ui.available_width() - reserve_port).max(60.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(name_w, 20.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let name_resp = ui.add(
                                egui::Label::new(
                                    RichText::new(&name)
                                        .size(14.0)
                                        .family(Weight::SemiBold.family())
                                        .color(palette.text_primary),
                                )
                                .truncate()
                                .sense(Sense::click()),
                            );
                            name_resp.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Link,
                                    true,
                                    format!("Inspect {name}"),
                                )
                            });
                            let name_resp =
                                name_resp.on_hover_text(format!("{name}\nClick to inspect"));
                            if name_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if name_resp.clicked() {
                                let store = Arc::clone(container_store);
                                let cid = container.id.clone();
                                rt.spawn(async move {
                                    store.select_for_inspection(Some(&cid)).await;
                                });
                            }
                        },
                    );
                    if !full_table && let Some(first_port) = browser_ports.first() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            render_port_chip_button(
                                ui,
                                palette,
                                first_port,
                                container.is_running(),
                                22.0,
                            );
                        });
                    }
                });

                let sub_text = if full_table {
                    format!("{} · {short_id}", container.image)
                } else {
                    format!("{} · {status_detail}", container.image)
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(sub_text)
                            .monospace()
                            .size(12.0)
                            .color(palette.text_secondary),
                    )
                    .truncate(),
                )
                .on_hover_text(format!("{}\nID: {}", container.image, container.id));
            });
        },
    );

    // 3. Ports column (full table)
    if let Some(ports_rect) = cols.ports {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(ports_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(first_port) = browser_ports.first() {
                    render_port_chip_button(
                        ui,
                        palette,
                        first_port,
                        container.is_running(),
                        24.0,
                    );
                    if browser_ports.len() > 1 {
                        let rest = browser_ports.len() - 1;
                        let all_list = browser_ports
                            .iter()
                            .map(|p| p.label())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let btn = egui::Button::new(
                            RichText::new(format!("+{rest}"))
                                .monospace()
                                .size(12.0)
                                .color(palette.text_secondary),
                        )
                        .fill(palette.surface_inset)
                        .stroke(Stroke::new(1.0, palette.border))
                        .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
                        .min_size(Vec2::new(26.0, 24.0));
                        let more_ports = ui.add(btn);
                        more_ports.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                format!("Show {rest} more ports"),
                            )
                        });
                        if more_ports.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let more_ports = more_ports.on_hover_text(all_list);
                        Popup::menu(&more_ports).show(|ui| {
                            for port in &browser_ports {
                                if let Some(url) = port.browser_url()
                                    && ui
                                        .add_enabled(
                                            container.is_running(),
                                            egui::Button::new(format!("{} ↗", port.label())),
                                        )
                                        .clicked()
                                {
                                    let _ = open::that(&url);
                                    ui.close();
                                }
                            }
                        });
                    }
                } else {
                    ui.label(
                        RichText::new("—")
                            .monospace()
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                }
            },
        );
    }

    // 4. Status column (full table)
    if let Some(status_rect) = cols.status {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(status_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (dot_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 3.5, dot_color);
                        ui.add(
                            egui::Label::new(
                                RichText::new(container.state.label())
                                    .size(13.0)
                                    .family(Weight::Medium.family())
                                    .color(state_text_color),
                            )
                            .selectable(false),
                        );
                        if let Some((health_label, tone)) = health {
                            let (fill, fg) = match tone {
                                HealthTone::Healthy => (palette.running_fill, palette.running_text),
                                HealthTone::Unhealthy => {
                                    (palette.destructive_fill, palette.destructive)
                                }
                                HealthTone::Starting => (palette.warning_fill, palette.warning_text),
                            };
                            Frame::new()
                                .fill(fill)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(health_label).size(12.0).color(fg),
                                        )
                                        .selectable(false),
                                    );
                                });
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(&status_detail)
                                .size(12.0)
                                .color(palette.text_secondary),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&container.status);
                });
            },
        );
    }

    // 5. CPU column (full table, right-aligned)
    if let Some(cpu_rect) = cols.cpu {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(cpu_rect)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                let (cpu_str, cpu_color) = if container.is_running() {
                    if let Some(s) = stats {
                        let color = if s.cpu_percent >= 1.0 {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        };
                        (format!("{:.1}%", s.cpu_percent), color)
                    } else {
                        ("—".to_string(), palette.text_muted)
                    }
                } else {
                    ("—".to_string(), palette.text_muted)
                };
                ui.label(
                    RichText::new(cpu_str)
                        .monospace()
                        .size(13.0)
                        .color(cpu_color),
                );
            },
        );
    }

    // 6. Memory column (full table, right-aligned)
    if let Some(mem_rect) = cols.memory {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(mem_rect)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                let (mem_str, mem_color, mem_tip) = if container.is_running() {
                    if let Some(s) = stats {
                        let used = if s.mem_usage_bytes > 0 {
                            format_bytes_binary(s.mem_usage_bytes)
                        } else {
                            s.mem_usage_raw
                                .split('/')
                                .next()
                                .map(str::trim)
                                .filter(|v| !v.is_empty())
                                .unwrap_or("—")
                                .to_string()
                        };
                        let color = if used == "—" {
                            palette.text_muted
                        } else {
                            palette.text_primary
                        };
                        let tip = if !s.mem_usage_raw.is_empty() {
                            Some(format!("{} ({:.1}% of limit)", s.mem_usage_raw, s.mem_percent))
                        } else {
                            None
                        };
                        (used, color, tip)
                    } else {
                        ("—".to_string(), palette.text_muted, None)
                    }
                } else {
                    ("—".to_string(), palette.text_muted, None)
                };
                let resp = ui.add(
                    egui::Label::new(
                        RichText::new(mem_str)
                            .monospace()
                            .size(13.0)
                            .color(mem_color),
                    )
                    .truncate(),
                );
                if let Some(tip) = mem_tip {
                    resp.on_hover_text(tip);
                }
            },
        );
    }

    // 7. Actions column (right-aligned, uniform 30px height)
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(cols.actions)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().button_padding = Vec2::new(14.0, 4.0);
            let more =
                compact_icon_button(ui, palette, UiIcon::MoreHoriz, "More actions", true, None);
            Popup::menu(&more).show(|ui| {
                if container.is_running() {
                    if ui.button("Pause").clicked() {
                        let store = Arc::clone(container_store);
                        let cid = container.id.clone();
                        rt.spawn(async move { store.pause(&cid).await });
                        ui.close();
                    }
                } else if container.is_paused()
                    && ui.button("Unpause").clicked()
                {
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    rt.spawn(async move { store.unpause(&cid).await });
                    ui.close();
                }

                if ui
                    .add_enabled(container.is_running(), egui::Button::new("Shell"))
                    .clicked()
                {
                    container_store.open_shell(&container.id);
                    ui.close();
                }

                if ui.button("Logs").clicked() {
                    ui_state.inspector_tab = ContainerInspectorTab::Logs;
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    let rt_clone = rt.clone();
                    rt.spawn(async move {
                        store.select_for_inspection(Some(&cid)).await;
                        store.start_log_stream(&cid, &rt_clone);
                    });
                    ui.close();
                }
                if ui.button("Inspect").clicked() {
                    ui_state.inspector_tab = ContainerInspectorTab::Inspect;
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    rt.spawn(async move { store.select_for_inspection(Some(&cid)).await });
                    ui.close();
                }
                if ui.button("Stats").clicked() {
                    ui_state.inspector_tab = ContainerInspectorTab::Stats;
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    rt.spawn(async move { store.select_for_inspection(Some(&cid)).await });
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        container.is_running() || container.is_paused(),
                        egui::Button::new(RichText::new("Kill").color(palette.destructive)),
                    )
                    .clicked()
                {
                    *active_modal = Some(ActiveModal::ConfirmDestructive(
                        DestructiveConfirmation::standard(
                            format!("Kill {}?", container.display_name()),
                            format!(
                                "This sends SIGKILL to stop '{}' immediately without graceful shutdown.",
                                container.display_name()
                            ),
                            "Kill",
                            DestructiveActionKind::KillContainer {
                                id: container.id.clone(),
                            },
                        ),
                    ));
                    ui.close();
                }
                if ui
                    .button(RichText::new("Remove").color(palette.destructive))
                    .clicked()
                {
                    let should_force = container.is_running() || container.is_paused();
                    let msg = if should_force {
                        format!(
                            "Container '{}' is active and will be force-removed (rm -f). Any unpersisted container state will be lost.",
                            container.display_name()
                        )
                    } else {
                        format!(
                            "Container '{}' and its writable layer will be permanently removed.",
                            container.display_name()
                        )
                    };
                    *active_modal = Some(ActiveModal::ConfirmDestructive(
                        DestructiveConfirmation::standard(
                            format!("Remove {}?", container.display_name()),
                            msg,
                            "Remove",
                            DestructiveActionKind::RemoveContainer {
                                id: container.id.clone(),
                                force: should_force,
                            },
                        ),
                    ));
                    ui.close();
                }
            });

            let can_restart = container.is_running() || container.is_paused();
            if compact_icon_button(
                ui,
                palette,
                UiIcon::Refresh,
                if can_restart {
                    "Restart container"
                } else {
                    "Start the container to restart it"
                },
                !is_in_flight && can_restart,
                None,
            )
            .clicked()
            {
                let store = Arc::clone(container_store);
                let cid = container.id.clone();
                rt.spawn(async move { store.restart(&cid).await });
            }

            if is_in_flight {
                ui.spinner();
            } else if container.is_running() {
                if compact_secondary_button(ui, palette, "Stop", true).clicked() {
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    rt.spawn(async move { store.stop(&cid).await });
                }
            } else if container.is_paused() {
                if compact_primary_button(ui, palette, "Unpause", true).clicked() {
                    let store = Arc::clone(container_store);
                    let cid = container.id.clone();
                    rt.spawn(async move { store.unpause(&cid).await });
                }
            } else if compact_primary_button(ui, palette, "Start", true).clicked() {
                let store = Arc::clone(container_store);
                let cid = container.id.clone();
                rt.spawn(async move { store.start(&cid).await });
            }
        },
    );

    let now_hovered = ui.rect_contains_pointer(row_rect);
    ui.ctx().data_mut(|d| d.insert_temp(row_hover_id, now_hovered));
}

fn render_container_inspector(
    ui: &mut Ui,
    palette: &ColimaPalette,
    container: &Container,
    container_store: &Arc<ContainerStore>,
    ui_state: &mut ContainersUiState,
    rt: &tokio::runtime::Handle,
) {
    let stream_key = (container.id.clone(), ui_state.inspector_tab);
    if ui_state.last_stream_key.as_ref() != Some(&stream_key) {
        ui_state.last_stream_key = Some(stream_key);
        ui_state.revealed_env_ids.clear();
        if ui_state.inspector_tab == ContainerInspectorTab::Logs {
            container_store.start_log_stream(&container.id, rt);
        } else {
            container_store.stop_log_stream();
        }
    }

    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
    // Header
    let left_w = (ui.available_width() - 130.0).max(100.0);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(container.display_name())
                                .size(18.0)
                                .family(Weight::SemiBold.family())
                                .color(palette.text_primary),
                        )
                        .truncate(),
                    )
                    .on_hover_text(container.display_name());
                    container_state_badge(ui, palette, container.state);
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(&container.image)
                            .monospace()
                            .size(12.0)
                            .color(palette.text_secondary),
                    )
                    .truncate(),
                )
                .on_hover_text(&container.image);
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.spacing_mut().button_padding = Vec2::new(20.0, 6.0);
            if icon_button(ui, palette, UiIcon::Close, "Close inspector", true, None)
                .clicked()
            {
                let store = Arc::clone(container_store);
                rt.spawn(async move { store.select_for_inspection(None).await });
            }
            let shell_resp =
                secondary_button_enabled(ui, palette, "Shell", container.is_running())
                    .on_disabled_hover_text("Start the container to open a shell");
            if shell_resp.clicked() {
                container_store.open_shell(&container.id);
            }
        });
    });
    ui.add_space(14.0);
    segmented_control(
        ui,
        palette,
        &ContainerInspectorTab::ALL,
        &mut ui_state.inspector_tab,
        |t| t.title(),
    );
    ui.add_space(18.0);

    match ui_state.inspector_tab {
        ContainerInspectorTab::Logs => {
            let (log_lines, mut follow, is_streaming) = {
                let st = container_store.state();
                (st.log_lines.clone(), st.follow_logs, st.is_streaming_logs)
            };
            let query = ui_state.log_search_text.trim().to_ascii_lowercase();
            let filtered: Vec<&String> = if query.is_empty() {
                log_lines.iter().collect()
            } else {
                log_lines
                    .iter()
                    .filter(|l| l.to_ascii_lowercase().contains(&query))
                    .collect()
            };

            ui.horizontal(|ui| {
                search_input(ui, palette, &mut ui_state.log_search_text, "Filter logs…", 200.0, true);
                ui.add_space(6.0);
                if styled_checkbox(ui, palette, &mut follow, "Follow", "Follow logs", true).changed() {
                    container_store.state().follow_logs = follow;
                }
            });
            ui.add_space(14.0);

            Frame::new()
                .fill(palette.console_background)
                .stroke(Stroke::new(1.0, palette.console_border))
                .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
                .show(ui, |ui| {
                    terminal_header(
                        ui,
                        palette,
                        &format!("{} · stdout/stderr", container.display_name()),
                        is_streaming,
                        |ui| {
                            if console_action_button(
                                ui,
                                palette,
                                "Clear",
                                !log_lines.is_empty(),
                            )
                            .clicked()
                            {
                                container_store.clear_logs();
                            }
                            if !filtered.is_empty() {
                                let joined = filtered
                                    .iter()
                                    .map(|s| s.as_str())
                                    .collect::<Vec<_>>()
                                    .join("\n");
                                console_copy_button(
                                    ui,
                                    palette,
                                    ("ctr_logs_copy", &container.id),
                                    "Copy",
                                    &joined,
                                );
                            } else {
                                console_action_button(ui, palette, "Copy", false);
                            }
                        },
                    );

                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .stick_to_bottom(follow)
                        .show(ui, |ui| {
                            Frame::new().inner_margin(Margin::same(14)).show(ui, |ui| {
                                if filtered.is_empty() {
                                    let msg = if log_lines.is_empty() {
                                        "Waiting for container log output…".to_string()
                                    } else {
                                        format!(
                                            "No log lines match '{}'.",
                                            ui_state.log_search_text
                                        )
                                    };
                                    ui.label(
                                        RichText::new(msg)
                                            .monospace()
                                            .color(palette.console_muted_text),
                                    );
                                } else {
                                    for (idx, line) in filtered.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("{:>3}", idx + 1))
                                                    .monospace()
                                                    .size(12.0)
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
        ContainerInspectorTab::Stats => {
            let (history, latest) = {
                let st = container_store.state();
                let hist = st
                    .stats_history
                    .get(&container.id)
                    .cloned()
                    .unwrap_or_default();
                let lat = st
                    .stats_by_id
                    .get(&container.id)
                    .cloned()
                    .or_else(|| hist.last().cloned());
                (hist, lat)
            };

            ScrollArea::vertical().show(ui, |ui| {
                if !container.is_running() {
                    empty_state(
                        ui,
                        palette,
                        UiIcon::Activity,
                        "Container is stopped",
                        "Start the container to stream real-time CPU, memory, and I/O telemetry.",
                        palette.stopped_dot,
                        |_| {},
                    );
                } else if history.is_empty() && latest.is_none() {
                    ui.spinner();
                    ui.label("Collecting container stats…");
                } else {
                    if let Some(ref lat) = latest {
                        ui.columns(2, |cols| {
                            stat_card(
                                &mut cols[0],
                                palette,
                                "CPU",
                                &format!("{:.2}%", lat.cpu_percent),
                                None,
                                palette.accent,
                            );
                            let mem_val = if lat.mem_usage_raw.is_empty() {
                                format!("{:.1}%", lat.mem_percent)
                            } else {
                                lat.mem_usage_raw.clone()
                            };
                            stat_card(
                                &mut cols[1],
                                palette,
                                "Memory",
                                &mem_val,
                                Some(&format!("{:.1}% of limit", lat.mem_percent)),
                                palette.memory_tint,
                            );
                        });
                        ui.add_space(8.0);
                        ui.columns(2, |cols| {
                            stat_card(
                                &mut cols[0],
                                palette,
                                "Net I/O",
                                if lat.net_io.is_empty() {
                                    "—"
                                } else {
                                    &lat.net_io
                                },
                                None,
                                palette.disk_tint,
                            );
                            stat_card(
                                &mut cols[1],
                                palette,
                                "Block I/O",
                                if lat.block_io.is_empty() {
                                    "—"
                                } else {
                                    &lat.block_io
                                },
                                None,
                                palette.running_dot,
                            );
                        });
                        ui.add_space(10.0);
                    }

                    let cpu_vals: Vec<f64> = history.iter().map(|s| s.cpu_percent).collect();
                    let cpu_badge = history
                        .last()
                        .map(|s| format!("{:.2}%", s.cpu_percent))
                        .unwrap_or_else(|| "—".to_string());
                    sparkline_chart_card(
                        ui,
                        palette,
                        "CPU Utilization",
                        &cpu_badge,
                        &cpu_vals,
                        10.0,
                        "%",
                        palette.accent,
                    );
                    ui.add_space(10.0);

                    let mem_vals: Vec<f64> = history
                        .iter()
                        .map(|s| s.mem_usage_bytes as f64 / (1024.0 * 1024.0))
                        .collect();
                    let mem_badge = history
                        .last()
                        .filter(|s| !s.mem_usage_raw.is_empty())
                        .map(|s| s.mem_usage_raw.clone())
                        .unwrap_or_else(|| "—".to_string());
                    sparkline_chart_card(
                        ui,
                        palette,
                        "Memory Footprint",
                        &mem_badge,
                        &mem_vals,
                        16.0,
                        " MiB",
                        palette.memory_tint,
                    );
                }
            });
        }
        ContainerInspectorTab::Inspect => {
            if ui_state.last_inspect_id.as_deref() != Some(container.id.as_str()) {
                ui_state.last_inspect_id = Some(container.id.clone());
                let store = Arc::clone(container_store);
                let cid = container.id.clone();
                rt.spawn(async move { store.load_inspect(&cid).await });
            }

            let (info, inspect_error) = {
                let st = container_store.state();
                let info = st
                    .inspect_info
                    .as_ref()
                    .filter(|i| i.id == container.id || i.id.starts_with(&container.id))
                    .cloned();
                (info, st.inspect_error.clone())
            };

            ScrollArea::vertical().show(ui, |ui| {
                section_header(ui, palette, "Container Details", |ui| {
                    if secondary_button(ui, palette, "Reload").clicked() {
                        let store = Arc::clone(container_store);
                        let cid = container.id.clone();
                        rt.spawn(async move { store.load_inspect(&cid).await });
                    }
                });
                ui.add_space(8.0);

                if let Some(err) = inspect_error {
                    detail_card(ui, palette, |ui| {
                        ui.label(
                            RichText::new("Couldn't load container details")
                                .strong()
                                .color(palette.destructive),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(err).size(12.0).color(palette.text_secondary),
                            )
                            .wrap(),
                        );
                        ui.add_space(8.0);
                        if secondary_button(ui, palette, "Retry").clicked() {
                            let store = Arc::clone(container_store);
                            let cid = container.id.clone();
                            rt.spawn(async move { store.load_inspect(&cid).await });
                        }
                    });
                } else if let Some(info) = info {
                    ui.label(caption_text(
                        &format!("ENVIRONMENT VARIABLES ({})", info.env.len()),
                        palette.text_secondary,
                    ));
                    ui.add_space(8.0);
                    detail_card(ui, palette, |ui| {
                        if info.env.is_empty() {
                            ui.label("No environment variables configured.");
                        } else {
                            for (idx, env) in info.env.iter().enumerate() {
                                let is_secret = env.is_secret();
                                let revealed = !is_secret
                                    || ui_state.revealed_env_ids.contains(&env.id);
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&env.key)
                                                .monospace()
                                                .strong()
                                                .size(12.0)
                                                .color(palette.text_primary),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(&env.key);
                                    if is_secret {
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if secondary_button(
                                                    ui,
                                                    palette,
                                                    if revealed { "Hide" } else { "Reveal" },
                                                )
                                                .clicked()
                                                {
                                                    if ui_state
                                                        .revealed_env_ids
                                                        .contains(&env.id)
                                                    {
                                                        ui_state
                                                            .revealed_env_ids
                                                            .remove(&env.id);
                                                    } else {
                                                        ui_state
                                                            .revealed_env_ids
                                                            .insert(env.id.clone());
                                                    }
                                                }
                                            },
                                        );
                                    }
                                });
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(if revealed {
                                            &env.value
                                        } else {
                                            "••••••••"
                                        })
                                        .monospace()
                                        .size(12.0)
                                        .color(palette.text_secondary),
                                    )
                                    .wrap(),
                                );
                                if idx + 1 < info.env.len() {
                                    ui.add_space(12.0);
                                }
                            }
                        }
                    });

                    ui.add_space(18.0);
                    ui.label(caption_text(
                        &format!("MOUNTS ({})", info.mounts.len()),
                        palette.text_secondary,
                    ));
                    ui.add_space(8.0);
                    if info.mounts.is_empty() {
                        detail_card(ui, palette, |ui| {
                            ui.label("No mounts attached.");
                        });
                    } else {
                        for mount in &info.mounts {
                            detail_card(ui, palette, |ui| {
                                ui.horizontal(|ui| {
                                    let mt = if mount.mount_type.is_empty() {
                                        "mount"
                                    } else {
                                        &mount.mount_type
                                    };
                                    meta_chip(ui, palette, mt, false, None);
                                    meta_chip(
                                        ui,
                                        palette,
                                        if mount.read_only { "RO" } else { "RW" },
                                        true,
                                        if mount.read_only {
                                            None
                                        } else {
                                            Some(palette.accent)
                                        },
                                    );
                                });
                                ui.add_space(4.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "{} → {}",
                                            mount.source, mount.destination
                                        ))
                                        .monospace()
                                        .size(12.0),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.add_space(6.0);
                        }
                    }

                    ui.add_space(18.0);
                    ui.label(caption_text(
                        &format!("PORTS ({})", info.ports.len()),
                        palette.text_secondary,
                    ));
                    ui.add_space(8.0);
                    detail_card(ui, palette, |ui| {
                        if info.ports.is_empty() {
                            ui.label("No port bindings configured.");
                        } else {
                            for p in &info.ports {
                                ui.add(
                                    egui::Label::new(RichText::new(p).monospace().size(12.0))
                                        .wrap(),
                                );
                            }
                        }
                    });

                    ui.add_space(18.0);
                    ui.label(caption_text(
                        &format!("NETWORKS ({})", info.networks.len()),
                        palette.text_secondary,
                    ));
                    ui.add_space(8.0);
                    if info.networks.is_empty() {
                        detail_card(ui, palette, |ui| {
                            ui.label("No networks attached.");
                        });
                    } else {
                        for net in &info.networks {
                            detail_card(ui, palette, |ui| {
                                ui.label(RichText::new(&net.name).strong().size(12.0));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "IP: {} · Gateway: {}",
                                            if net.ip_address.is_empty() {
                                                "—"
                                            } else {
                                                &net.ip_address
                                            },
                                            if net.gateway.is_empty() {
                                                "—"
                                            } else {
                                                &net.gateway
                                            }
                                        ))
                                        .monospace()
                                        .size(12.0),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.add_space(6.0);
                        }
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading inspect metadata…");
                    });
                }
            });
        }
        ContainerInspectorTab::Exec => {
            colima_card(ui, palette, 25, None, |ui| {
                section_header(ui, palette, "Interactive Shell", |_| {});
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Launches Terminal.app inside '{}' using bash with automatic fallback to sh.",
                            container.display_name()
                        ))
                        .size(13.0)
                        .color(palette.text_secondary),
                    )
                    .wrap(),
                );
                ui.add_space(14.0);
                let shell_btn = primary_button_enabled(
                    ui,
                    palette,
                    "Open shell in Terminal",
                    container.is_running(),
                )
                .on_disabled_hover_text("Start the container to open an interactive shell");
                if shell_btn.clicked() {
                    container_store.open_shell(&container.id);
                }
                if !container.is_running() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Start the container before opening an interactive shell.",
                        )
                        .size(12.0)
                        .color(palette.text_secondary),
                    );
                }
            });
        }
    }
}

/// Full-width white card for one inspect section.
fn detail_card(ui: &mut Ui, palette: &ColimaPalette, add_contents: impl FnOnce(&mut Ui)) {
    colima_card(ui, palette, 25, None, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui);
    });
}
