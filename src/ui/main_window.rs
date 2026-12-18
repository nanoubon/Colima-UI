use std::sync::{Arc, Mutex};

use egui::{
    Align, ComboBox, CornerRadius, CursorIcon, Frame, Layout, Margin, Panel,
    RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::core::settings::{AppSettings, AppearanceMode};
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::profile::{ColimaProfile, ProfileStatus};
use crate::models::profile_create::HostCapabilities;
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use crate::ui::components::{brand_mark, caption_text, compact_icon_button, paint_focus_ring, paint_icon};
use crate::ui::components::{
    empty_state, icon_button, meta_chip, notice_banner, paint_sky, primary_button,
    NoticeKind, UiIcon,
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

    // The title bar is hidden (see main.rs), so pressing in the top strip moves the window.
    let drag_strip = ui.max_rect().with_max_y(ui.max_rect().top() + 28.0);
    if ui.input(|i| i.pointer.primary_pressed() && i.pointer.press_origin().is_some_and(|p| drag_strip.contains(p))) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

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
            .inner_margin(Margin { left: 24, right: 24, top: 48, bottom: 24 })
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

    Panel::left("command_rail_sidebar")
        .resizable(true)
        .default_size(264.0)
        .size_range(248.0..=320.0)
        .frame(
            Frame::new()
                .fill(palette.shell_background)
                .inner_margin(Margin { left: 16, right: 16, top: 44, bottom: 20 }),
        )
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // Brand header
            ui.horizontal(|ui| {
                brand_mark(ui, palette, 42.0);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.add_space(1.0);
                    ui.label(
                        RichText::new("Colima")
                            .size(20.0)
                            .family(Weight::Bold.family())
                            .color(palette.text_primary),
                    );
                    let status_text = format!("{running_count} of {} running", profiles.len());
                    ui.label(RichText::new(status_text).size(12.0).color(
                        if running_count > 0 { palette.running_text } else { palette.text_secondary },
                    ));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, palette, UiIcon::Refresh, "Refresh profiles (⌘R)", true, Some(palette.accent)).clicked() {
                        let store = Arc::clone(profile_store);
                        rt.spawn(async move { store.refresh(false).await });
                    }
                });
            });

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.set_min_height(30.0);
                ui.label(caption_text("VIRTUAL MACHINES", palette.text_secondary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if small_outline_button(ui, palette, "+  New").clicked() {
                        *active_modal = Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
                    }
                });
            });
            ui.add_space(8.0);

            // Bottom dock: divider, docker context, host summary
            Panel::bottom("sidebar_bottom_dock")
                .frame(Frame::new().fill(palette.shell_background))
                .show_separator_line(false)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(line, CornerRadius::ZERO, palette.border_strong);
                    ui.add_space(18.0);
                    if !docker_contexts.is_empty() {
                        let current_name = docker_contexts
                            .iter()
                            .find(|c| c.current)
                            .map(|c| c.name.clone())
                            .unwrap_or_default();
                        let mut selected = current_name.clone();
                        ui.horizontal(|ui| {
                            ui.set_min_height(30.0);
                            let label = ui.label(RichText::new("Context").size(13.0).family(Weight::Medium.family()).color(palette.text_secondary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ComboBox::from_id_salt("sidebar_docker_context")
                                    .selected_text(RichText::new(&selected).monospace().size(13.0))
                                    .width(128.0)
                                    .truncate()
                                    .height(30.0)
                                    .icon({
                                        let color = palette.text_secondary;
                                        move |ui, rect, _, _| paint_icon(ui.painter(), rect.expand(3.0), UiIcon::ChevronDown, color)
                                    })
                                    .show_ui(ui, |ui| {
                                        for ctx in &docker_contexts {
                                            ui.selectable_value(&mut selected, ctx.name.clone(), &ctx.name);
                                        }
                                    })
                                    .response
                                    .labelled_by(label.id);
                            });
                        });
                        if selected != current_name && !selected.is_empty() {
                            let store = Arc::clone(profile_store);
                            rt.spawn(async move { store.select_docker_context(&selected).await });
                        }
                        ui.add_space(19.0);
                    }

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            let host_label = if host.is_apple_silicon { "Apple Silicon" } else { "Intel Mac" };
                            ui.label(RichText::new(host_label).size(14.0).family(Weight::SemiBold.family()).color(palette.text_primary));
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(format!("{} cores · {} GB", host.cpu_count, host.memory_gb))
                                    .size(12.0)
                                    .family(mono_semibold_family())
                                    .color(palette.text_secondary),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            if icon_button(ui, palette, UiIcon::Settings, "Settings (⌘,)", true, None).clicked() {
                                *active_modal = Some(ActiveModal::Settings);
                            }
                            let mut mode = settings.lock().expect("settings lock").data.appearance_mode;
                            let mode_icon = match mode {
                                AppearanceMode::Dark => UiIcon::Moon,
                                AppearanceMode::Light => UiIcon::Sun,
                                AppearanceMode::System => UiIcon::Monitor,
                            };
                            let mode_tip = format!("Appearance: {} (click to switch)", mode.label());
                            if icon_button(ui, palette, mode_icon, &mode_tip, true, Some(mode_icon.tint(palette))).clicked() {
                                mode = mode.cycle_next();
                                settings.lock().expect("settings lock").set_appearance_mode(mode);
                            }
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
                    ui.add_space(6.0);
                }
            });
        });

    egui::CentralPanel::default()
        .frame(Frame::new().fill(palette.canvas_background))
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
                    UiIcon::Monitor,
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
                let profile_page = matches!(effective_selection, SidebarSelection::Overview(_));
                let area = ui.available_rect_before_wrap().shrink(12.0);
                let sky = area.with_max_y(area.top() + if profile_page { 264.0 } else { 192.0 });
                paint_sky(ui, palette, sky, if profile_page { 1.0 } else { 0.14 });
                match effective_selection {
                    SidebarSelection::Overview(_) => {
                        render_profile_detail(
                            ui,
                            palette,
                            profile,
                            profile_store,
                            container_store,
                            image_store,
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
                    UiIcon::Layers,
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

    // Only the selected profile gets a card; the others are quiet rows.
    let (fill, stroke) = if is_current {
        (palette.glass(), Stroke::new(1.0, palette.glass_edge()))
    } else {
        (egui::Color32::TRANSPARENT, Stroke::new(1.0, egui::Color32::TRANSPARENT))
    };
    Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
        .inner_margin(Margin { left: 8, right: 8, top: 8, bottom: 8 })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.horizontal(|ui| {
                // A single target for the name, runtime and summary. Keep power controls separate.
                let size = Vec2::new(ui.available_width() - 34.0, 44.0);
                let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                let response = response.on_hover_cursor(CursorIcon::PointingHand);
                response.widget_info(|| egui::WidgetInfo::labeled(
                    egui::Role::Link, true, format!("Show {}", profile.name),
                ));
                if response.hovered() {
                    ui.painter().rect_filled(rect, 7, palette.surface_hover);
                }
                paint_focus_ring(ui, palette, rect, &response, 7);
                if response.clicked() {
                    profile_store.state().sidebar_selection =
                        Some(SidebarSelection::Overview(profile.name.clone()));
                }
                let specs = hardware_summary(profile);
                let summary = specs.join(" · ");
                let details = [Some(summary.as_str()), profile.arch.as_deref()]
                    .into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                response.on_hover_text(format!("{} · {}\n{details}", profile.name, profile.status.as_str()));

                let mut info = ui.new_child(egui::UiBuilder::new()
                    .max_rect(rect.shrink2(Vec2::new(5.0, 1.0)))
                    .layout(Layout::top_down(Align::LEFT)));
                info.spacing_mut().interact_size.y = 0.0;
                info.horizontal(|ui| {
                    ui.set_min_height(24.0);
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, dot_color);
                    ui.add_space(7.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(runtime) = profile.runtime.as_deref().filter(|s| !s.is_empty()) {
                            meta_chip(ui, palette, runtime, false, Some(palette.accent_cyan));
                            ui.add_space(6.0);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let name = RichText::new(&profile.name).size(14.0)
                                .family(Weight::SemiBold.family()).color(palette.text_primary);
                            ui.add(egui::Label::new(name).truncate().selectable(false));
                        });
                    });
                });
                info.add_space(2.0);
                info.horizontal(|ui| {
                    ui.add_space(15.0);
                    let text = if profile.is_running() {
                        summary
                    } else {
                        let status = profile.status.as_str();
                        let hardware = specs[..specs.len().min(2)].join(" · ");
                        if hardware.is_empty() { status.to_owned() } else { format!("{status} · {hardware}") }
                    };
                    let label = RichText::new(text).size(12.0).color(palette.text_secondary);
                    ui.add(egui::Label::new(label).truncate().selectable(false));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_in_flight {
                        ui.add_sized(Vec2::splat(28.0), egui::Spinner::new());
                    } else if profile.is_running() {
                        if compact_icon_button(ui, palette, UiIcon::Stop, "Stop profile", true, Some(palette.stopped_dot)).clicked() {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.stop(&pname).await });
                        }
                    } else if compact_icon_button(ui, palette, UiIcon::Play, "Start profile", true, Some(palette.accent)).clicked() {
                        {
                            let mut st = profile_store.state();
                            st.sidebar_selection = Some(SidebarSelection::Overview(profile.name.clone()));
                            st.selected_profile_tab = ProfileTab::Logs;
                        }
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.start(&pname).await });
                    }
                });
            });
            if !is_current {
                return;
            }

            ui.add_space(8.0);
            let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(line, CornerRadius::ZERO, palette.border);
            ui.add_space(6.0);
            sidebar_nav_row(
                ui,
                palette,
                SidebarSelection::Overview(profile.name.clone()),
                current_selection,
                None,
                profile_store,
            );
            if profile.is_running() {
                sidebar_nav_row(
                    ui,
                    palette,
                    SidebarSelection::Containers(profile.name.clone()),
                    current_selection,
                    running_container_count.filter(|&n| n > 0),
                    profile_store,
                );
                sidebar_nav_row(
                    ui,
                    palette,
                    SidebarSelection::Images(profile.name.clone()),
                    current_selection,
                    image_count,
                    profile_store,
                );
            }
        });
}


/// Compact outlined button ("+ New") from the sidebar header.
fn small_outline_button(ui: &mut Ui, palette: &ColimaPalette, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label).size(13.0).family(Weight::Medium.family()).color(palette.accent_text),
    )
    .fill(palette.tinted_surface(palette.accent))
    .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.35)))
    .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
    .min_size(Vec2::new(64.0, 28.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_focus_ring(ui, palette, resp.rect, &resp, ColimaMetrics::PILL_RADIUS);
    resp
}

fn sidebar_nav_row(
    ui: &mut Ui,
    palette: &ColimaPalette,
    target: SidebarSelection,
    current_selection: Option<&SidebarSelection>,
    badge_count: Option<usize>,
    profile_store: &Arc<ProfileStore>,
) {
    let (icon, title) = match &target {
        SidebarSelection::Overview(_) => (UiIcon::Monitor, "Overview"),
        SidebarSelection::Containers(_) => (UiIcon::Cube, "Containers"),
        SidebarSelection::Images(_) => (UiIcon::Layers, "Images"),
    };
    let is_selected = current_selection == Some(&target);
    let desired = Vec2::new(ui.available_width().max(80.0), 34.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    let fill = if is_selected {
        palette.hero_glow_idle
    } else if resp.hovered() {
        palette.surface_hover
    } else {
        egui::Color32::TRANSPARENT
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(17), fill);
    paint_focus_ring(ui, palette, rect, &resp, 17);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, is_selected, title));

    let inner_rect = rect.shrink2(Vec2::new(8.0, 2.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(count) = badge_count {
                let tint = if is_selected { palette.text_primary } else { palette.text_secondary };
                let label = RichText::new(count.to_string()).size(12.0)
                    .family(Weight::Medium.family()).color(tint);
                ui.add(egui::Label::new(label).selectable(false));
            }
            let rem_w = ui.available_width().max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(rem_w, inner_rect.height()),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (color, weight) = if is_selected {
                        (palette.text_primary, Weight::SemiBold)
                    } else {
                        (palette.text_secondary, Weight::Regular)
                    };
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    paint_icon(ui.painter(), icon_rect, icon, color);
                    ui.add(
                        egui::Label::new(RichText::new(title).size(13.0).family(weight.family()).color(color))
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

fn hardware_summary(profile: &ColimaProfile) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(cpus) = profile.cpus {
        parts.push(format!("{cpus} CPU"));
    }
    if let Some(mem) = profile.formatted_memory() {
        parts.push(mem);
    }
    if let Some(disk) = profile.formatted_disk() {
        parts.push(disk);
    }
    parts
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
