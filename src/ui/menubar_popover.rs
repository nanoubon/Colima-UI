use std::sync::{Arc, Mutex};

use egui::{Align, ComboBox, CornerRadius, CursorIcon, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

use crate::core::format::format_bytes_binary;
use crate::core::settings::AppSettings;
use crate::core::settings::AppearanceMode;
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::container::Container;
use crate::models::profile::ColimaProfile;
use crate::models::profile_create::HostCapabilities;
use crate::stores::profile_store::{ProfileStore, SidebarSelection};
use crate::ui::components::heading_text;
use crate::ui::components::{
    caption_text, colima_card, destructive_button_enabled, destructive_icon_button, empty_state,
    filled_icon_button, icon_button, meta_chip, notice_banner, paint_icon, primary_button,
    profile_status_badge, secondary_button, NoticeKind, UiIcon,
};
use crate::ui::onboarding::{render_onboarding, OnboardingUiState};

pub enum PopoverIntent {
    None,
    OpenMainWindow,
    OpenNewProfile,
    OpenContainers(String),
    Quit,
}

#[allow(clippy::too_many_arguments)]
pub fn render_menubar_popover(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile_store: &Arc<ProfileStore>,
    settings: &Arc<Mutex<AppSettings>>,
    onboarding_state: &mut OnboardingUiState,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) -> PopoverIntent {
    let mut intent = PopoverIntent::None;

    let (
        is_colima_missing,
        profiles,
        docker_contexts,
        running_count,
        last_error,
        status_by_profile,
        running_containers_by_profile,
    ) = {
        let st = profile_store.state();
        (
            st.is_colima_missing(),
            st.profiles.clone(),
            st.docker_contexts.clone(),
            st.running_count(),
            st.last_error.clone(),
            st.status_by_profile.clone(),
            st.running_containers_by_profile.clone(),
        )
    };

    if is_colima_missing {
        Frame::new()
            .fill(palette.canvas_background)
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    render_onboarding(ui, palette, profile_store, settings, onboarding_state, rt);
                });
            });
        return intent;
    }

    // Header: the sidebar's brand block at popover scale.
    Frame::new()
        .inner_margin(Margin { left: 16, right: 16, top: 16, bottom: 4 })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                ui.painter().rect_filled(mark, CornerRadius::same(8), palette.accent_button);
                paint_icon(ui.painter(), mark.shrink(5.0), UiIcon::Layers, palette.on_accent);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.label(heading_text("Colima UI").size(16.0).color(palette.text_primary));
                        if running_count > 0 {
                            meta_chip(
                                ui,
                                palette,
                                &format!("{running_count} active"),
                                false,
                                Some(palette.running_dot),
                            );
                        }
                    });
                    let plural = if profiles.len() == 1 { "" } else { "s" };
                    ui.label(
                        RichText::new(format!(
                            "{} VM{plural} · {}C · {} GB",
                            profiles.len(),
                            host.cpu_count,
                            host.memory_gb
                        ))
                        .size(12.0)
                        .family(mono_semibold_family())
                        .color(palette.text_secondary),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    if icon_button(ui, palette, UiIcon::Refresh, "Refresh profiles", true, None).clicked() {
                        let store = Arc::clone(profile_store);
                        rt.spawn(async move { store.refresh(false).await });
                    }
                    let mode = settings.lock().expect("settings lock").data.appearance_mode;
                    let mode_icon = match mode {
                        AppearanceMode::Dark => UiIcon::Moon,
                        AppearanceMode::Light => UiIcon::Sun,
                        AppearanceMode::System => UiIcon::Monitor,
                    };
                    let mode_tip = format!("Appearance: {} (click to switch)", mode.label());
                    if icon_button(ui, palette, mode_icon, &mode_tip, true, None).clicked() {
                        settings.lock().expect("settings lock").set_appearance_mode(mode.cycle_next());
                    }
                });
            });
        });

    if let Some(err) = last_error {
        Frame::new().inner_margin(Margin::symmetric(16, 8)).show(ui, |ui| {
            if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                profile_store.dismiss_error();
            }
        });
    }

    // Footer pinned at bottom
    egui::Panel::bottom("menubar_popover_footer")
        .frame(
            Frame::new()
                .fill(palette.canvas_background)
                .inner_margin(Margin { left: 16, right: 16, top: 0, bottom: 16 }),
        )
        .show_separator_line(false)
        .show(ui, |ui| {
            let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(line, CornerRadius::ZERO, palette.border);
            ui.add_space(12.0);
            if !docker_contexts.is_empty() {
                let current_name = docker_contexts
                    .iter()
                    .find(|c| c.current)
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                let mut selected = current_name.clone();
                ui.horizontal(|ui| {
                    let label = ui.label(
                        RichText::new("Docker context")
                            .size(13.0)
                            .family(Weight::Medium.family())
                            .color(palette.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ComboBox::from_id_salt("popover_docker_context")
                            .selected_text(RichText::new(&selected).monospace().size(13.0))
                            .width(160.0)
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
                ui.add_space(12.0);
            }

            ui.horizontal(|ui| {
                if secondary_button(ui, palette, "+ New profile…").clicked() {
                    intent = PopoverIntent::OpenNewProfile;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if destructive_button_enabled(ui, palette, "Quit", false, true).clicked() {
                        intent = PopoverIntent::Quit;
                    }
                    if primary_button(ui, palette, "Open window").clicked() {
                        intent = PopoverIntent::OpenMainWindow;
                    }
                });
            });
        });

    // Body
    ScrollArea::vertical().show(ui, |ui| {
        Frame::new().inner_margin(Margin { left: 16, right: 16, top: 8, bottom: 16 }).show(ui, |ui| {
            if profiles.is_empty() {
                empty_state(
                    ui,
                    palette,
                    UiIcon::Monitor,
                    "No profiles yet",
                    "Create a Colima profile to manage Linux VMs and containers.",
                    palette.accent,
                    |ui| {
                        if primary_button(ui, palette, "Create profile").clicked() {
                            intent = PopoverIntent::OpenNewProfile;
                        }
                    },
                );
            } else {
                for profile in &profiles {
                    if let Some(next_intent) = render_popover_profile_card(
                        ui,
                        palette,
                        profile,
                        status_by_profile.get(&profile.name),
                        running_containers_by_profile
                            .get(&profile.name)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]),
                        profile_store,
                        rt,
                    ) {
                        intent = next_intent;
                    }
                    ui.add_space(12.0);
                }
            }
        });
    });

    intent
}

fn render_popover_profile_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    status: Option<&crate::models::profile::ColimaStatus>,
    running_containers: &[Container],
    profile_store: &Arc<ProfileStore>,
    rt: &tokio::runtime::Handle,
) -> Option<PopoverIntent> {
    let mut intent = None;
    let is_in_flight = profile_store.state().is_in_flight(&profile.name);

    colima_card(ui, palette, 16, None, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    if is_in_flight {
                        ui.spinner();
                    } else if profile.is_running() {
                        if filled_icon_button(ui, palette, UiIcon::Stop, "Stop profile").clicked() {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.stop(&pname).await });
                        }
                        if icon_button(ui, palette, UiIcon::Refresh, "Restart profile", true, None).clicked() {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.restart(&pname).await });
                        }
                    } else if filled_icon_button(ui, palette, UiIcon::Play, "Start profile").clicked() {
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.start(&pname).await });
                    }

                    let rem_w = ui.available_width().max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(rem_w, ui.available_height()),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&profile.name)
                                        .size(16.0)
                                        .family(Weight::SemiBold.family())
                                        .color(palette.text_primary),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&profile.name);
                            profile_status_badge(ui, palette, profile.status);
                        },
                    );
                });
            });

            ui.add_space(10.0);
            // The sidebar card's mono summary line; a label wraps where a row of chip frames would clip.
            let runtime = status
                .and_then(|s| s.runtime.as_deref())
                .or(profile.runtime.as_deref());
            let arch = status
                .and_then(|s| s.arch.as_deref())
                .or(profile.arch.as_deref())
                .map(|a| if a == "aarch64" { "arm64" } else { a });
            let cpus = status.and_then(|s| s.cpu).or(profile.cpus).map(|c| format!("{c}C"));
            let mem = status.and_then(|s| s.memory).or(profile.memory).map(format_bytes_binary);
            let disk = status.and_then(|s| s.disk).or(profile.disk).map(format_bytes_binary);
            let k8s = status.and_then(|s| s.kubernetes).or(profile.kubernetes) == Some(true);
            let summary = [runtime.map(str::to_string), arch.map(str::to_string), cpus, mem, disk, k8s.then(|| "K8s".to_string())]
                .into_iter()
                .flatten()
                .map(|part| part.replace(' ', "\u{a0}")) // wrap between parts, never inside "100 GiB"
                .collect::<Vec<_>>()
                .join(" · ");
            if !summary.is_empty() {
                ui.add(
                    egui::Label::new(
                        RichText::new(summary).size(13.0).family(mono_semibold_family()).color(palette.text_secondary),
                    )
                    .wrap(),
                );
            }

            if profile.is_running() {
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(caption_text("CONTAINERS", palette.text_secondary).size(12.0));
                    meta_chip(
                        ui,
                        palette,
                        &format!("{} running", running_containers.len()),
                        false,
                        None,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .link(RichText::new("Show all ›").size(13.0).family(Weight::Medium.family()))
                            .clicked()
                        {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Containers(profile.name.clone()));
                            intent = Some(PopoverIntent::OpenContainers(profile.name.clone()));
                        }
                    });
                });
                ui.add_space(8.0);

                if running_containers.is_empty() {
                    ui.label(
                        RichText::new("No running containers")
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                } else {
                    Frame::new()
                        .fill(palette.surface_inset)
                        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
                        .inner_margin(Margin::symmetric(10, 10))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            for container in running_containers.iter().take(5) {
                                let is_stopping = profile_store
                                    .state()
                                    .is_popover_container_in_flight(&container.id, &profile.name);
                                ui.horizontal(|ui| {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if is_stopping {
                                            ui.spinner();
                                        } else if destructive_icon_button(
                                            ui,
                                            palette,
                                            UiIcon::Stop,
                                            &format!("Stop {}", container.display_name()),
                                            true,
                                        )
                                        .clicked()
                                        {
                                            let store = Arc::clone(profile_store);
                                            let cid = container.id.clone();
                                            let pname = profile.name.clone();
                                            rt.spawn(async move {
                                                store.stop_popover_container(&cid, &pname).await;
                                            });
                                        }

                                        let (chip_fill, chip_fg, chip_border) =
                                            palette.chip_colors(Some(palette.accent));
                                        for port in container.unique_browser_ports().into_iter().take(1) {
                                            if let Some(url) = port.browser_url() {
                                                let btn = egui::Button::new(
                                                    RichText::new(format!("{} ↗", port.label()))
                                                        .monospace()
                                                        .size(12.0)
                                                        .color(chip_fg),
                                                )
                                                .fill(chip_fill)
                                                .stroke(Stroke::new(1.0, chip_border))
                                                .corner_radius(CornerRadius::same(ColimaMetrics::PILL_RADIUS))
                                                .min_size(Vec2::new(0.0, 24.0));
                                                let btn_resp = ui
                                                    .add(btn)
                                                    .on_hover_text(&url);
                                                if btn_resp.hovered() {
                                                    ui.ctx()
                                                        .set_cursor_icon(CursorIcon::PointingHand);
                                                }
                                                if btn_resp.clicked() {
                                                    let _ = open::that(&url);
                                                }
                                            }
                                        }

                                        let rem_w = ui.available_width().max(70.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(rem_w, ui.available_height()),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                let (dot_rect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(8.0),
                                                    egui::Sense::hover(),
                                                );
                                                ui.painter().circle_filled(
                                                    dot_rect.center(),
                                                    3.5,
                                                    palette.running_dot,
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(container.display_name())
                                                            .size(13.0)
                                                            .family(Weight::Medium.family())
                                                            .color(palette.text_primary),
                                                    )
                                                    .truncate(),
                                                )
                                                .on_hover_text(container.display_name());
                                            },
                                        );
                                    });
                                });
                            }
                        });
                }
            }
    });

    intent
}

