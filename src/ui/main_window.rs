use std::sync::{Arc, Mutex};

use egui::{
    Align, ComboBox, CornerRadius, CursorIcon, Frame, Layout, Margin, Panel, RichText, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

use crate::core::settings::{AppSettings, AppearanceMode};
use crate::core::theme::ColimaPalette;
use crate::models::profile::{ColimaProfile, ProfileStatus};
use crate::models::profile_create::HostCapabilities;
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::paint_focus_ring;
use crate::ui::components::{
    brand_mark, empty_state, icon_button, meta_chip, notice_banner, primary_button,
    secondary_button, NoticeKind, UiIcon,
};
use crate::ui::containers_view::{render_containers_view, ContainersUiState};
use crate::ui::images_view::{render_images_view, ImagesUiState};
use crate::ui::onboarding::{render_onboarding, OnboardingUiState};
use crate::ui::profile_detail::{render_profile_detail, ProfileDetailUiState};
use crate::ui::sheets::{ActiveModal, NewProfileSheetState};

#[derive(Default)]
pub struct MainWindowUiState {
    pub onboarding: OnboardingUiState,
    pub profile_detail: ProfileDetailUiState,
    pub containers: ContainersUiState,
    pub images: ImagesUiState,
    last_synced_profile: Option<(String, bool, Option<String>)>,
}

#[allow(clippy::too_many_arguments)]
pub fn render_main_window(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    settings: &Arc<Mutex<AppSettings>>,
    ui_state: &mut MainWindowUiState,
    active_modal: &mut Option<ActiveModal>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) {
    ensure_valid_selection(profile_store);
    sync_engine_stores(profile_store, container_store, image_store, ui_state);

    let (is_colima_missing, profiles, docker_contexts, running_count, last_error, sidebar_selection) = {
        let st = profile_store.state();
        (
            st.is_colima_missing(),
            st.profiles.clone(),
            st.docker_contexts.clone(),
            st.running_count(),
            st.last_error.clone(),
            st.sidebar_selection.clone(),
        )
    };

    let selected_profile = sidebar_selection
        .as_ref()
        .and_then(|sel| profiles.iter().find(|p| p.name == sel.profile_name()))
        .or_else(|| profiles.first())
        .cloned();

    if is_colima_missing {
        Frame::new()
            .fill(palette.canvas_background)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                render_onboarding(
                    ui,
                    palette,
                    profile_store,
                    settings,
                    &mut ui_state.onboarding,
                    rt,
                );
            });
        return;
    }

    // Fill outer backdrop with shell_background so the floating CentralPanel island reads cleanly.
    ui.painter()
        .rect_filled(ui.max_rect(), CornerRadius::ZERO, palette.shell_background);

    // Left Command Rail Sidebar (248px - 320px resizable, 268px default)
    Panel::left("command_rail_sidebar")
        .resizable(true)
        .default_size(268.0)
        .size_range(248.0..=320.0)
        .frame(
            Frame::new()
                .fill(palette.shell_background)
                .inner_margin(Margin::symmetric(12, 14)),
        )
        .show(ui, |ui| {
            // Brand Header
            ui.horizontal(|ui| {
                brand_mark(ui, palette, 32.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Colima UI").strong().size(15.0));
                    let badge_text = if running_count > 0 {
                        format!("{running_count} Active")
                    } else {
                        "Idle".to_string()
                    };
                    meta_chip(
                        ui,
                        palette,
                        &badge_text,
                        false,
                        Some(if running_count > 0 {
                            palette.running_dot
                        } else {
                            palette.stopped_dot
                        }),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(
                        ui,
                        palette,
                        UiIcon::Refresh,
                        "Refresh profiles (⌘R)",
                        true,
                        None,
                    )
                    .clicked()
                    {
                        let store = Arc::clone(profile_store);
                        rt.spawn(async move { store.refresh(false).await });
                    }
                });
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("VIRTUAL MACHINES")
                        .size(11.0)
                        .strong()
                        .color(palette.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "+ New").clicked() {
                        *active_modal =
                            Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
                    }
                });
            });
            ui.add_space(6.0);

            // Bottom System Dock
            Panel::bottom("sidebar_bottom_dock")
                .frame(Frame::new().fill(palette.shell_background))
                .show(ui, |ui| {
                    if !docker_contexts.is_empty() {
                        let current_name = docker_contexts
                            .iter()
                            .find(|c| c.current)
                            .map(|c| c.name.clone())
                            .unwrap_or_default();
                        let mut selected = current_name.clone();
                        Frame::new()
                            .fill(palette.surface.gamma_multiply(0.85))
                            .stroke(Stroke::new(1.0, palette.border))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Context")
                                            .size(11.0)
                                            .strong()
                                            .color(palette.text_secondary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ComboBox::from_id_salt("sidebar_docker_context")
                                            .selected_text(&selected)
                                            .width(136.0)
                                            .show_ui(ui, |ui| {
                                                for ctx in &docker_contexts {
                                                    ui.selectable_value(
                                                        &mut selected,
                                                        ctx.name.clone(),
                                                        &ctx.name,
                                                    );
                                                }
                                            });
                                    });
                                });
                            });
                        if selected != current_name && !selected.is_empty() {
                            let store = Arc::clone(profile_store);
                            rt.spawn(async move { store.select_docker_context(&selected).await });
                        }
                        ui.add_space(6.0);
                    }

                    Frame::new()
                        .fill(palette.surface.gamma_multiply(0.85))
                        .stroke(Stroke::new(1.0, palette.border))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            let left_w = (ui.available_width() - 68.0).max(80.0);
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(left_w, 0.0),
                                    Layout::top_down(Align::LEFT),
                                    |ui| {
                                        let host_label = if host.is_apple_silicon {
                                            "Apple Silicon"
                                        } else {
                                            "Intel Mac"
                                        };
                                        ui.label(RichText::new(host_label).size(11.5).strong());
                                        ui.label(
                                            RichText::new(format!(
                                                "{}C · {} GB RAM",
                                                host.cpu_count, host.memory_gb
                                            ))
                                            .monospace()
                                            .size(10.5)
                                            .color(palette.text_secondary),
                                        );
                                    },
                                );
                                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                    if icon_button(
                                        ui,
                                        palette,
                                        UiIcon::Settings,
                                        "Settings (⌘,)",
                                        true,
                                        None,
                                    )
                                    .clicked()
                                    {
                                        *active_modal = Some(ActiveModal::Settings);
                                    }
                                    let mut mode = settings
                                        .lock()
                                        .expect("settings lock")
                                        .data
                                        .appearance_mode;
                                    let mode_icon = match mode {
                                        AppearanceMode::Dark => UiIcon::Moon,
                                        AppearanceMode::Light => UiIcon::Sun,
                                        AppearanceMode::System => UiIcon::Monitor,
                                    };
                                    let mode_tip =
                                        format!("Appearance: {} (click to switch)", mode.label());
                                    if icon_button(ui, palette, mode_icon, &mode_tip, true, None)
                                        .clicked()
                                    {
                                        mode = mode.cycle_next();
                                        settings
                                            .lock()
                                            .expect("settings lock")
                                            .set_appearance_mode(mode);
                                    }
                                });
                            });
                        });
                });

            // Profile Cards List
            ScrollArea::vertical().show(ui, |ui| {
                for profile in &profiles {
                    render_sidebar_profile_card(
                        ui,
                        palette,
                        profile,
                        selected_profile
                            .as_ref()
                            .is_some_and(|p| p.name == profile.name),
                        sidebar_selection.as_ref(),
                        profile_store,
                        container_store,
                        image_store,
                        rt,
                    );
                    ui.add_space(8.0);
                }
            });
        });

    // Floating Detail Workspace Island
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.canvas_background)
                .stroke(Stroke::new(1.0, palette.border_strong))
                .corner_radius(CornerRadius::same(12))
                .outer_margin(Margin::same(6)),
        )
        .show(ui, |ui| {
            if let Some(err) = last_error {
                Frame::new().inner_margin(Margin::symmetric(20, 10)).show(ui, |ui| {
                    if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                        profile_store.dismiss_error();
                    }
                });
            }

            if profiles.is_empty() {
                empty_state(
                    ui,
                    palette,
                    "VM",
                    "No profiles yet",
                    "Create a Colima profile to launch Linux virtual machines, containers, and local images.",
                    palette.accent,
                    |ui| {
                        if primary_button(ui, palette, "Create profile").clicked() {
                            *active_modal =
                                Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
                        }
                    },
                );
            } else if let Some(ref profile) = selected_profile {
                let effective_selection = sidebar_selection
                    .unwrap_or_else(|| SidebarSelection::Overview(profile.name.clone()));
                match effective_selection {
                    SidebarSelection::Overview(_) => {
                        render_profile_detail(
                            ui,
                            palette,
                            profile,
                            profile_store,
                            &mut ui_state.profile_detail,
                            active_modal,
                            host,
                            rt,
                        );
                    }
                    SidebarSelection::Containers(_) => {
                        let profile_name = profile.name.clone();
                        let store_for_cb = Arc::clone(profile_store);
                        render_containers_view(
                            ui,
                            palette,
                            profile,
                            container_store,
                            profile_store,
                            &mut ui_state.containers,
                            active_modal,
                            move || {
                                store_for_cb.state().sidebar_selection =
                                    Some(SidebarSelection::Images(profile_name));
                            },
                            rt,
                        );
                    }
                    SidebarSelection::Images(_) => {
                        render_images_view(
                            ui,
                            palette,
                            profile,
                            image_store,
                            container_store,
                            profile_store,
                            &mut ui_state.images,
                            active_modal,
                            rt,
                        );
                    }
                }
            } else {
                empty_state(
                    ui,
                    palette,
                    "UI",
                    "Select a profile",
                    "Choose a Colima profile from the sidebar to inspect its configuration and workloads.",
                    palette.accent,
                    |_| {},
                );
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn render_sidebar_profile_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    is_current: bool,
    current_selection: Option<&SidebarSelection>,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    rt: &tokio::runtime::Handle,
) {
    let is_in_flight = profile_store.state().is_in_flight(&profile.name);
    let dot_color = match profile.status {
        ProfileStatus::Running => palette.running_dot,
        ProfileStatus::Stopped | ProfileStatus::Unknown => palette.stopped_dot,
        ProfileStatus::Broken => palette.destructive,
    };

    let running_container_count = {
        let ctr_st = container_store.state();
        if ctr_st.active_profile_name.as_deref() == Some(profile.name.as_str()) {
            Some(ctr_st.running_containers().len())
        } else {
            profile_store
                .state()
                .running_containers_by_profile
                .get(&profile.name)
                .map(|v| v.len())
        }
    };
    let image_count = {
        let img_st = image_store.state();
        if img_st.active_profile_name.as_deref() == Some(profile.name.as_str())
            && !img_st.images.is_empty()
        {
            Some(img_st.images.len())
        } else {
            None
        }
    };

    Frame::new()
        .fill(if is_current {
            palette.surface
        } else {
            palette.surface.gamma_multiply(0.65)
        })
        .stroke(Stroke::new(
            1.0,
            if is_current {
                palette.border_strong
            } else {
                palette.border
            },
        ))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            let left_w = (ui.available_width() - 36.0).max(80.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 0.0),
                    Layout::left_to_right(Align::Min),
                    |ui| {
                        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 4.0, dot_color);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let name_resp = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(&profile.name).strong().size(13.5),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_text(&profile.name);
                                if name_resp.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                if name_resp.clicked() {
                                    profile_store.state().sidebar_selection =
                                        Some(SidebarSelection::Overview(profile.name.clone()));
                                }
                                if let Some(ref rt_name) = profile.runtime
                                    && !rt_name.is_empty()
                                {
                                    meta_chip(ui, palette, rt_name, true, None);
                                }
                            });
                            let summary = hardware_summary(profile);
                            if !summary.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(summary)
                                            .monospace()
                                            .size(10.5)
                                            .color(palette.text_secondary),
                                    )
                                    .truncate(),
                                );
                            }
                        });
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if is_in_flight {
                        ui.spinner();
                    } else if profile.is_running() {
                        if icon_button(
                            ui,
                            palette,
                            UiIcon::Stop,
                            "Stop profile",
                            true,
                            Some(palette.destructive),
                        )
                        .clicked()
                        {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.stop(&pname).await });
                        }
                    } else if icon_button(
                        ui,
                        palette,
                        UiIcon::Play,
                        "Start profile",
                        true,
                        Some(palette.accent),
                    )
                    .clicked()
                    {
                        {
                            let mut st = profile_store.state();
                            st.sidebar_selection =
                                Some(SidebarSelection::Overview(profile.name.clone()));
                            st.selected_profile_tab = ProfileTab::Logs;
                        }
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.start(&pname).await });
                    }
                });
            });

            ui.add_space(6.0);
            sidebar_nav_row(
                ui,
                palette,
                "Overview",
                SidebarSelection::Overview(profile.name.clone()),
                current_selection,
                None,
                if profile.is_running() {
                    None
                } else {
                    Some(profile.status.as_str())
                },
                profile_store,
            );
            if profile.is_running() {
                sidebar_nav_row(
                    ui,
                    palette,
                    "Containers",
                    SidebarSelection::Containers(profile.name.clone()),
                    current_selection,
                    running_container_count.filter(|&n| n > 0),
                    None,
                    profile_store,
                );
                sidebar_nav_row(
                    ui,
                    palette,
                    "Images",
                    SidebarSelection::Images(profile.name.clone()),
                    current_selection,
                    image_count,
                    None,
                    profile_store,
                );
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn sidebar_nav_row(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    target: SidebarSelection,
    current_selection: Option<&SidebarSelection>,
    badge_count: Option<usize>,
    status_label: Option<&str>,
    profile_store: &Arc<ProfileStore>,
) {
    let is_selected = current_selection == Some(&target);
    let desired = Vec2::new(ui.available_width().max(80.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    let fill = if is_selected {
        palette.sidebar_selected_fill
    } else if resp.hovered() {
        palette.surface_hover
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if is_selected {
        Stroke::new(1.0, palette.accent.gamma_multiply(0.35))
    } else {
        Stroke::NONE
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(7), fill);
    if stroke != Stroke::NONE {
        painter.rect_stroke(
            rect,
            CornerRadius::same(7),
            stroke,
            egui::StrokeKind::Inside,
        );
    }

    paint_focus_ring(ui, palette, rect, &resp, 7);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, is_selected, title));

    let inner_rect = rect.shrink2(Vec2::new(8.0, 2.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(count) = badge_count {
                meta_chip(
                    ui,
                    palette,
                    &count.to_string(),
                    true,
                    Some(palette.running_dot),
                );
            } else if let Some(lbl) = status_label {
                meta_chip(ui, palette, lbl, false, None);
            }
            let rem_w = ui.available_width().max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(rem_w, inner_rect.height()),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let text = RichText::new(title).size(12.5).color(if is_selected {
                        palette.text_primary
                    } else {
                        palette.text_secondary
                    });
                    ui.add(
                        egui::Label::new(if is_selected { text.strong() } else { text })
                            .selectable(false),
                    );
                },
            );
        });
    });

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        profile_store.state().sidebar_selection = Some(target);
    }
}

fn hardware_summary(profile: &ColimaProfile) -> String {
    let mut parts = Vec::new();
    if let Some(cpus) = profile.cpus {
        parts.push(format!("{cpus}C"));
    }
    if let Some(mem) = profile.formatted_memory() {
        parts.push(mem);
    }
    if let Some(disk) = profile.formatted_disk() {
        parts.push(disk);
    }
    if let Some(ref arch) = profile.arch {
        parts.push(if arch == "aarch64" {
            "arm64".to_string()
        } else {
            arch.clone()
        });
    }
    parts.join(" · ")
}

fn ensure_valid_selection(profile_store: &Arc<ProfileStore>) {
    let mut st = profile_store.state();
    let selection_valid = st
        .sidebar_selection
        .as_ref()
        .is_some_and(|sel| st.profiles.iter().any(|p| p.name == sel.profile_name()));
    if !selection_valid {
        st.sidebar_selection = st
            .profiles
            .first()
            .map(|p| SidebarSelection::Overview(p.name.clone()));
    }
}

fn sync_engine_stores(
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    ui_state: &mut MainWindowUiState,
) {
    let selected_profile = {
        let st = profile_store.state();
        st.sidebar_selection
            .as_ref()
            .and_then(|sel| st.profiles.iter().find(|p| p.name == sel.profile_name()))
            .or_else(|| st.profiles.first())
            .cloned()
    };

    let Some(profile) = selected_profile else {
        if ui_state.last_synced_profile.is_some() {
            ui_state.last_synced_profile = None;
            container_store.configure(None, None);
            image_store.configure(None, None);
        }
        return;
    };

    let engine = if profile.is_running() {
        Some(profile_store.engine_for_profile(&profile))
    } else {
        None
    };
    let key = (
        profile.name.clone(),
        profile.is_running(),
        engine.as_ref().map(|e| e.context_label().to_string()),
    );
    if ui_state.last_synced_profile.as_ref() == Some(&key) {
        return;
    }
    ui_state.last_synced_profile = Some(key);
    container_store.configure(Some(&profile.name), engine.clone());
    image_store.configure(Some(&profile.name), engine);
}
