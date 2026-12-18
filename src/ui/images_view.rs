use std::sync::Arc;

use egui::{
    Align, CornerRadius, CursorIcon, Frame, Key, Layout, Margin, ProgressBar, RichText,
    ScrollArea, Ui, Vec2,
};

use crate::core::format::ByteSizeParser;
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::container::RunContainerConfig;
use crate::models::image::{DockerImage, DockerVolume, PullProgress};
use crate::models::profile::ColimaProfile;
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::{ImageStore, UsageFilter};
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::{
    caption_text, colima_card, compact_primary_button, compact_secondary_button, copy_button,
    destructive_button_enabled, destructive_icon_button, empty_state, heading_text, icon_button,
    launchpad_tile, meta_chip, notice_banner, primary_button, primary_button_enabled, search_input,
    secondary_button, secondary_button_enabled, section_header, segmented_control, status_pill,
    styled_checkbox, styled_text_input, NoticeKind, UiIcon, BUTTON_HEIGHT,
    bounded_label, profile_identifier, PAGE_HEADER, PAGE_BODY,
};
use crate::ui::sheets::{
    ActiveModal, DestructiveActionKind, DestructiveConfirmation, ImageInspectSheetState,
    RunContainerSheetState, TagImageSheetState,
};

#[derive(Default)]
pub struct ImagesUiState {
    pub show_prune_notice: bool,
    pub last_prune_notice_seen: Option<String>,
    pub last_profile_id: Option<String>,
    pub last_profile_running: Option<bool>,
}

const QUICK_PULL_SUGGESTIONS: &[(&str, &str)] = &[
    ("nginx:alpine", "Web server"),
    ("postgres:16-alpine", "PostgreSQL"),
    ("redis:7-alpine", "Redis cache"),
    ("alpine:latest", "Minimal Linux"),
];

#[allow(clippy::too_many_arguments)]
pub fn render_images_view(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    image_store: &Arc<ImageStore>,
    container_store: &Arc<ContainerStore>,
    profile_store: &Arc<ProfileStore>,
    ui_state: &mut ImagesUiState,
    active_modal: &mut Option<ActiveModal>,
    rt: &tokio::runtime::Handle,
) {
    let profile_changed = ui_state.last_profile_id.as_deref() != Some(profile.name.as_str())
        || ui_state.last_profile_running != Some(profile.is_running());

    if profile_changed {
        ui_state.last_profile_id = Some(profile.name.clone());
        ui_state.last_profile_running = Some(profile.is_running());
        if profile.is_running() {
            let ctr_store = Arc::clone(container_store);
            let img_store = Arc::clone(image_store);
            let rt_clone = rt.clone();
            rt.spawn(async move {
                let need_refresh = {
                    let st = ctr_store.state();
                    st.containers.is_empty() && !st.has_loaded_once
                };
                if need_refresh {
                    ctr_store.refresh(true).await;
                }
                let ctr_for_cb = Arc::clone(&ctr_store);
                img_store.start_polling(
                    Arc::new(move || ctr_for_cb.state().active_container_images()),
                    &rt_clone,
                );
            });
        } else {
            image_store.stop_polling();
        }
    }

    if !profile.is_running() {
        let is_in_flight = profile_store.state().is_in_flight(&profile.name);
        empty_state(
            ui,
            palette,
            UiIcon::Layers,
            "Start profile to manage images",
            &format!(
                "Profile '{}' is currently {}.",
                profile.name,
                profile.status.as_str().to_ascii_lowercase()
            ),
            palette.memory_tint,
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

    let run_context_name = {
        let runtime = profile
            .runtime
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if runtime == "containerd" {
            None
        } else {
            Some(profile.docker_context_name())
        }
    };

    let (
        images,
        filtered_images,
        volumes,
        filtered_volumes,
        image_filter,
        volume_filter,
        mut volume_search_text,
        selectable_image_refs,
        selectable_volume_names,
        selected_image_refs,
        selected_volume_names,
        disk_usage,
        total_disk_summary,
        capabilities,
        in_flight_ids,
        mut pull_reference,
        pull_progress,
        is_pulling,
        mut search_text,
        is_loading,
        has_loaded_once,
        last_error,
        last_prune_notice,
    ) = {
        let st = image_store.state();
        (
            st.images.clone(),
            st.filtered_images(),
            st.volumes.clone(),
            st.filtered_volumes(),
            st.image_filter,
            st.volume_filter,
            st.volume_search_text.clone(),
            st.selectable_image_refs(),
            st.selectable_volume_names(),
            st.visible_selected_image_refs(),
            st.visible_selected_volume_names(),
            st.disk_usage.clone(),
            st.total_disk_summary(),
            st.capabilities,
            st.in_flight_ids.clone(),
            st.pull_reference.clone(),
            st.pull_progress.clone(),
            st.is_pulling,
            st.search_text.clone(),
            st.is_loading,
            st.has_loaded_once,
            st.last_error.clone(),
            st.last_prune_notice.clone(),
        )
    };

    let images_filtered = !search_text.trim().is_empty() || image_filter != UsageFilter::All;
    let image_no_match = no_match_message("images", &search_text, image_filter);
    // Engines without volume in-use info ignore the usage filter (see `filtered_volumes`).
    let volume_usage = if capabilities.supports_volume_in_use {
        volume_filter
    } else {
        UsageFilter::All
    };
    let volumes_filtered = !volume_search_text.trim().is_empty() || volume_usage != UsageFilter::All;
    let volume_no_match = no_match_message("volumes", &volume_search_text, volume_usage);

    if ui_state.last_prune_notice_seen != last_prune_notice {
        ui_state.last_prune_notice_seen = last_prune_notice.clone();
        ui_state.show_prune_notice = last_prune_notice.is_some();
    }

    ui.spacing_mut().item_spacing.y = 0.0;
    Frame::new().inner_margin(PAGE_HEADER).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(heading_text("Images").size(26.0).color(palette.text_primary));
            profile_identifier(ui, palette, &profile.name, 180.0);
            meta_chip(
                ui,
                palette,
                &format!(
                    "{} local",
                    count_label(filtered_images.len(), images.len(), images_filtered)
                ),
                true,
                Some(palette.memory_tint),
            );


            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
                if secondary_button(ui, palette, "Refresh").clicked() {
                    let ctr_store = Arc::clone(container_store);
                    let img_store = Arc::clone(image_store);
                    rt.spawn(async move {
                        ctr_store.refresh(false).await;
                        let active = ctr_store.state().active_container_images();
                        img_store.refresh(active, false).await;
                    });
                }

                let prune = secondary_button(ui, palette, "Prune…");
                egui::Popup::menu(&prune).show(|ui| {
                    if ui
                        .button("Prune dangling images")
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        *active_modal = Some(ActiveModal::ConfirmDestructive(
                            DestructiveConfirmation::standard(
                                "Prune dangling images?",
                                format!(
                                    "Removes untagged (<none>:<none>) image layers on profile '{}'. Tagged and in-use images will not be deleted.",
                                    profile.name
                                ),
                                "Prune dangling",
                                DestructiveActionKind::PruneDanglingImages,
                            ),
                        ));
                        ui.close();
                    }
                    if ui
                        .button(
                            RichText::new("Prune all unused images…").color(palette.destructive),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        *active_modal = Some(ActiveModal::ConfirmDestructive(
                            DestructiveConfirmation::strong(
                                "Prune all unused images?",
                                format!(
                                    "Removes EVERY image not currently referenced by an existing container on profile '{}' (docker image prune -a). Future runs will need to pull them again.",
                                    profile.name
                                ),
                                profile.name.clone(),
                                "Prune all unused",
                                DestructiveActionKind::PruneAllUnusedImages,
                            ),
                        ));
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .button(RichText::new("Prune unused volumes…").color(palette.destructive))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        *active_modal = Some(ActiveModal::ConfirmDestructive(
                            DestructiveConfirmation::strong(
                                "Prune unused volumes?",
                                format!(
                                    "Permanently deletes EVERY volume not used by an existing container on profile '{}' (volume prune -a), including database data of stopped-and-removed containers.",
                                    profile.name
                                ),
                                profile.name.clone(),
                                "Prune volumes",
                                DestructiveActionKind::PruneVolumes,
                            ),
                        ));
                        ui.close();
                    }
                });
            });
        });
        ui.add_space(ColimaMetrics::SECTION_GAP);
    });

    ScrollArea::vertical().show(ui, |ui| {
        Frame::new().inner_margin(PAGE_BODY).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;

            if let Some(err) = last_error {
                if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                    image_store.dismiss_error();
                }
                ui.add_space(16.0);
            }
            if ui_state.show_prune_notice
                && let Some(notice) = last_prune_notice
            {
                if notice_banner(ui, palette, NoticeKind::Success, &notice, false) {
                    ui_state.show_prune_notice = false;
                }
                ui.add_space(16.0);
            }

            if capabilities.supports_system_df && !total_disk_summary.is_empty() {
                page_card(ui, palette, "Disk usage", |ui| {
                    let summary = RichText::new(&total_disk_summary).size(13.0).color(palette.text_secondary);
                    bounded_label(ui, summary, ui.available_width() - 8.0);
                }, |ui| {
                    // Each bar is a share of the reported Docker total. Skip all bars if any size is unknown.
                    let sizes: Option<Vec<_>> = disk_usage.iter()
                        .map(|item| ByteSizeParser::parse_bytes(&item.size))
                        .collect();
                    let total = sizes.as_ref().map(|v| v.iter().map(|&n| n as f64).sum::<f64>());
                    ui.spacing_mut().item_spacing.x = 20.0;
                    ui.columns(disk_usage.len(), |cols| {
                        for (index, (col, item)) in cols.iter_mut().zip(&disk_usage).enumerate() {
                            let width = col.available_width();
                            col.spacing_mut().item_spacing.y = 6.0;
                            let title = caption_text(&item.usage_type.to_uppercase(), palette.text_secondary);
                            bounded_label(col, title, width);
                            let size = RichText::new(&item.size).size(21.0)
                                .family(Weight::SemiBold.family()).color(palette.text_primary);
                            bounded_label(col, size, width);
                            if let (Some(sizes), Some(total)) = (&sizes, total) && total > 0.0 {
                                let share = (sizes[index] as f64 / total) as f32;
                                let tint = match item.usage_type.as_str() {
                                    "Images" => palette.memory_tint,
                                    "Containers" => palette.accent_cyan,
                                    "Local Volumes" | "Volumes" => palette.disk_tint,
                                    _ => palette.accent,
                                };
                                col.visuals_mut().extreme_bg_color = palette.tinted_surface(tint);
                                col.add(ProgressBar::new(share).desired_width(width)
                                    .desired_height(5.0).corner_radius(3).fill(tint))
                                    .on_hover_text(format!("{:.1}% of reported disk usage", share * 100.0));
                            }
                        }
                    });
                });
                ui.add_space(ColimaMetrics::SECTION_GAP);
            }

            page_card(ui, palette, "Local images", |ui| {
                if search_input(ui, palette, &mut search_text, "Search repositories or tags…", 240.0, true).1 {
                    image_store.state().search_text = search_text;
                }
            }, |ui| {
                let can_pull = !pull_reference.trim().is_empty() && !is_pulling;
                Frame::new()
                    .fill(palette.surface_inset)
                    .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if primary_button_enabled(ui, palette, "Pull", can_pull).clicked() {
                                    image_store.start_pull(None, rt);
                                }
                                let clear_reserve = if pull_reference.is_empty() { 0.0 } else { 40.0 };
                                let input_w = (ui.available_width() - clear_reserve).max(120.0);
                                let pull_resp = styled_text_input(
                                    ui,
                                    palette,
                                    &mut pull_reference,
                                    "Pull image from registry (e.g. nginx:alpine)",
                                    input_w,
                                    true,
                                );
                                let mut pull_changed = pull_resp.changed();
                                if !pull_reference.is_empty() {
                                    let escaped = pull_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape));
                                    let clicked = icon_button(ui, palette, UiIcon::Close, "Clear pull input", true, None).clicked();
                                    if escaped || clicked {
                                        pull_reference.clear();
                                        pull_changed = true;
                                    }
                                }
                                if pull_changed {
                                    image_store.state().pull_reference = pull_reference.clone();
                                }
                                if pull_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && can_pull {
                                    image_store.start_pull(None, rt);
                                }
                            });
                        });
                    });
                ui.add_space(12.0);
                if is_pulling {
                    render_pull_progress(ui, palette, pull_progress.as_ref(), image_store);
                    ui.add_space(12.0);
                }
                if images.is_empty() {
                    if is_loading && !has_loaded_once {
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label(RichText::new("Loading local images…").color(palette.text_secondary));
                        });
                    } else {
                        ui.vertical_centered(|ui| {
                            ui.label(heading_text("No local images yet").size(18.0).color(palette.text_primary));
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "Pull an image from a registry above, or start with a curated base image below.",
                                    )
                                    .color(palette.text_secondary),
                                )
                                .wrap(),
                            );
                        });
                        ui.add_space(17.0);
                        ui.spacing_mut().item_spacing.x = 14.0;
                        for pair in QUICK_PULL_SUGGESTIONS.chunks(2) {
                            ui.columns(2, |cols| {
                                for (idx, (reference, subtitle)) in pair.iter().enumerate() {
                                    if launchpad_tile(
                                        &mut cols[idx],
                                        palette,
                                        UiIcon::Layers,
                                        reference,
                                        subtitle,
                                        !is_pulling,
                                        Some("Image pull already in progress"),
                                    )
                                    .clicked()
                                    {
                                        image_store.start_pull(Some(reference), rt);
                                    }
                                }
                            });
                            ui.add_space(14.0);
                        }
                    }
                } else {
                    let mut filter_mut = image_filter;
                    let mut bulk = None;
                    list_toolbar(
                        ui,
                        palette,
                        &mut filter_mut,
                        true,
                        &selectable_image_refs,
                        &selected_image_refs,
                        |sel| image_store.state().selected_image_refs = sel,
                        &mut bulk,
                    );
                    if filter_mut != image_filter {
                        image_store.state().image_filter = filter_mut;
                    }
                    if bulk == Some(true) {
                        let selected: Vec<&DockerImage> = filtered_images
                            .iter()
                            .filter(|i| selected_image_refs.contains(&i.removal_reference()))
                            .collect();
                        let count = selected_image_refs.len();
                        let in_use = selected.iter().filter(|i| i.in_use).count();
                        let mut message = format!(
                            "{count} selected image(s) will be removed from local storage on profile '{}': {}.",
                            profile.name,
                            name_list(selected.iter().map(|i| i.display_reference()).collect())
                        );
                        if in_use > 0 {
                            message.push_str(&format!(
                                " {in_use} of them are used by containers and will not be force-removed; they stay selected and an error is shown if removal fails."
                            ));
                        }
                        *active_modal = Some(ActiveModal::ConfirmDestructive(bulk_confirmation(
                            format!("Remove {count} selected image(s)?"),
                            message,
                            count,
                            &profile.name,
                            DestructiveActionKind::BulkRemoveSelectedImages,
                        )));
                    }
                    if filtered_images.is_empty() {
                    empty_state(
                        ui,
                        palette,
                        UiIcon::Filter,
                        "No matching images",
                        &image_no_match,
                        palette.stopped_dot,
                        |ui| {
                            if secondary_button(ui, palette, "Clear filters").clicked() {
                                let mut st = image_store.state();
                                st.search_text.clear();
                                st.image_filter = UsageFilter::All;
                            }
                        },
                    );
                    } else {
                    for (idx, image) in filtered_images.iter().enumerate() {
                        if idx > 0 {
                            ui.separator();
                        }
                        let is_in_flight = ImageStore::is_image_in_flight(&in_flight_ids, image);
                        render_image_row(
                            ui,
                            palette,
                            profile,
                            image,
                            is_in_flight,
                            selected_image_refs.contains(&image.removal_reference()),
                            &run_context_name,
                            image_store,
                            active_modal,
                            rt,
                        );
                    }
                    }
                }
            });

            ui.add_space(ColimaMetrics::SECTION_GAP);
            let volumes_title = format!(
                "Volumes ({})",
                count_label(filtered_volumes.len(), volumes.len(), volumes_filtered)
            );
            page_card(ui, palette, &volumes_title, |ui| {
                if search_input(ui, palette, &mut volume_search_text, "Filter volumes…", 240.0, true).1 {
                    image_store.state().volume_search_text = volume_search_text.clone();
                }
            }, |ui| {
                if volumes.is_empty() {
                    ui.vertical_centered(|ui| {
                        if is_loading && !has_loaded_once {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label(RichText::new("Loading volumes…").color(palette.text_secondary));
                        } else {
                            ui.label(heading_text("No volumes").size(18.0).color(palette.text_primary));
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Volumes created by containers appear here.")
                                    .color(palette.text_secondary),
                            );
                        }
                    });
                    return;
                }
                let mut filter_mut = volume_filter;
                let mut bulk = None;
                list_toolbar(
                    ui,
                    palette,
                    &mut filter_mut,
                    capabilities.supports_volume_in_use,
                    &selectable_volume_names,
                    &selected_volume_names,
                    |sel| image_store.state().selected_volume_names = sel,
                    &mut bulk,
                );
                if filter_mut != volume_filter {
                    image_store.state().volume_filter = filter_mut;
                }
                if bulk == Some(true) {
                    let selected: Vec<&DockerVolume> = filtered_volumes
                        .iter()
                        .filter(|v| selected_volume_names.contains(&v.name))
                        .collect();
                    let count = selected_volume_names.len();
                    let mut message = format!(
                        "All data stored in the {count} selected volume(s) on profile '{}' will be permanently deleted: {}.",
                        profile.name,
                        name_list(selected.iter().map(|v| v.name.clone()).collect())
                    );
                    let in_use = selected.iter().filter(|v| v.in_use).count();
                    if !capabilities.supports_volume_in_use {
                        message.push_str(" Volumes still used by a container cannot be removed; they stay selected and an error is shown.");
                    } else if in_use > 0 {
                        message.push_str(&format!(
                            " {in_use} of them are used by containers and cannot be removed; they stay selected and an error is shown."
                        ));
                    }
                    *active_modal = Some(ActiveModal::ConfirmDestructive(bulk_confirmation(
                        format!("Remove {count} selected volume(s)?"),
                        message,
                        count,
                        &profile.name,
                        DestructiveActionKind::BulkRemoveSelectedVolumes,
                    )));
                }
                if filtered_volumes.is_empty() {
                    empty_state(
                        ui,
                        palette,
                        UiIcon::Filter,
                        "No matching volumes",
                        &volume_no_match,
                        palette.stopped_dot,
                        |ui| {
                            if secondary_button(ui, palette, "Clear filters").clicked() {
                                let mut st = image_store.state();
                                st.volume_search_text.clear();
                                st.volume_filter = UsageFilter::All;
                            }
                        },
                    );
                }
                for (idx, vol) in filtered_volumes.iter().enumerate() {
                    if idx > 0 {
                        ui.separator();
                    }
                    let vol_in_flight =
                        in_flight_ids.contains(&ImageStore::volume_in_flight_key(&vol.name));
                    render_volume_row(
                        ui,
                        palette,
                        profile,
                        vol,
                        vol_in_flight,
                        selected_volume_names.contains(&vol.name),
                        image_store,
                        active_modal,
                    );
                }
            });
        });
    });
}

/// Full-width white card with a section title, optional right-aligned header controls, and body.
fn page_card(
    ui: &mut Ui,
    palette: &ColimaPalette,
    title: &str,
    header_right: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui),
) {
    colima_card(ui, palette, 20, None, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        section_header(ui, palette, title, header_right);
        ui.add_space(17.0);
        body(ui);
    });
}

fn render_pull_progress(
    ui: &mut Ui,
    palette: &ColimaPalette,
    pull_progress: Option<&PullProgress>,
    image_store: &Arc<ImageStore>,
) {
    let last_line = pull_progress
        .map(|p| p.last_line.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Starting pull…");
    Frame::new()
        .fill(palette.surface_inset)
        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if destructive_button_enabled(ui, palette, "Cancel", false, true).clicked() {
                        image_store.cancel_pull();
                    }
                    let rem_w = ui.available_width().max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(rem_w, ui.available_height()),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if let Some(frac) = pull_progress.and_then(|p| p.overall_fraction()) {
                                // The bar's track is `extreme_bg_color`, which equals the inset fill.
                                ui.visuals_mut().extreme_bg_color = palette.surface;
                                ui.add(
                                    ProgressBar::new(frac as f32)
                                        .desired_width(180.0)
                                        .desired_height(6.0)
                                        .corner_radius(3)
                                        .fill(palette.accent),
                                );
                                ui.label(
                                    RichText::new(format!("{}%", (frac * 100.0).round() as i32))
                                        .size(13.0)
                                        .family(mono_semibold_family())
                                        .color(palette.accent_text),
                                );
                            } else {
                                ui.spinner();
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(last_line)
                                        .monospace()
                                        .size(12.0)
                                        .color(palette.text_secondary),
                                )
                                .truncate(),
                            );
                        },
                    );
                });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn render_image_row(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    image: &DockerImage,
    is_in_flight: bool,
    is_selected: bool,
    run_context_name: &Option<String>,
    image_store: &Arc<ImageStore>,
    active_modal: &mut Option<ActiveModal>,
    rt: &tokio::runtime::Handle,
) {
    hover_row(ui, palette, 12, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(48.0);
                ui.spacing_mut().item_spacing.x = 10.0;
                let key = image.removal_reference();
                selection_checkbox(ui, palette, &image.display_reference(), is_selected, !is_in_flight, |checked| {
                    let mut st = image_store.state();
                    if checked {
                        st.selected_image_refs.insert(key.clone());
                    } else {
                        st.selected_image_refs.remove(&key);
                    }
                });
                // Two text lines (chip row + mono meta) are taller than the buttons.
                // Buttons first (right to left) so they always fit; the text takes what remains.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_in_flight {
                        ui.spinner();
                    } else {
                        if destructive_icon_button(
                            ui,
                            palette,
                            UiIcon::Trash,
                            &format!("Remove {}", image.display_reference()),
                            true,
                        )
                        .clicked()
                        {
                            let msg = if image.in_use {
                                format!(
                                    "Image '{}' ({}) is currently in use by one or more containers. Removing it will force-remove the tag '{}' (rmi -f); the image is deleted only if no other tags reference it.",
                                    image.display_reference(),
                                    image.short_id(),
                                    image.display_reference()
                                )
                            } else {
                                format!(
                                    "Image '{}' ({}) will be removed from local storage on profile '{}'.",
                                    image.display_reference(),
                                    image.short_id(),
                                    profile.name
                                )
                            };
                            *active_modal = Some(ActiveModal::ConfirmDestructive(
                                DestructiveConfirmation::standard(
                                    format!("Remove {}?", image.display_reference()),
                                    msg,
                                    "Remove",
                                    DestructiveActionKind::RemoveImage {
                                        reference: image.removal_reference(),
                                        force: image.in_use,
                                    },
                                ),
                            ));
                        }
                        if compact_secondary_button(ui, palette, "Inspect", true).clicked() {
                            let store = Arc::clone(image_store);
                            let id = image.id.clone();
                            rt.spawn(async move {
                                store.load_inspect_and_history(&id).await;
                            });
                            *active_modal = Some(ActiveModal::ImageInspect(ImageInspectSheetState {
                                image: image.clone(),
                                revealed_env_indices: Default::default(),
                            }));
                        }
                        if compact_secondary_button(ui, palette, "Tag", true).clicked() {
                            *active_modal = Some(ActiveModal::TagImage(TagImageSheetState {
                                image: image.clone(),
                                target_reference: String::new(),
                                is_submitting: false,
                            }));
                        }
                        if compact_primary_button(ui, palette, "Run", true).clicked() {
                            let initial_image = if image.is_dangling() {
                                image.id.clone()
                            } else {
                                image.display_reference()
                            };
                            *active_modal = Some(ActiveModal::RunContainer(RunContainerSheetState {
                                config: RunContainerConfig {
                                    image: initial_image,
                                    ..Default::default()
                                },
                                context_name: run_context_name.clone(),
                                is_submitting: false,
                            }));
                        }
                    }

                    let rem_w = ui.available_width().max(140.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(rem_w, ui.available_height()),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&image.repository)
                                            .size(14.0)
                                            .family(Weight::SemiBold.family())
                                            .color(if image.is_dangling() {
                                                palette.text_secondary
                                            } else {
                                                palette.text_primary
                                            }),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(image.display_reference());
                                meta_chip(ui, palette, &image.tag, true, Some(palette.memory_tint));
                                if image.is_dangling() {
                                    status_pill(
                                        ui,
                                        "Dangling",
                                        palette.warning_text,
                                        palette.warning_fill,
                                        palette.warning_fill,
                                    );
                                } else if image.in_use {
                                    status_pill(
                                        ui,
                                        "In use",
                                        palette.running_text,
                                        palette.running_fill,
                                        palette.running_fill,
                                    );
                                } else {
                                    status_pill(
                                        ui,
                                        "Unused",
                                        palette.stopped_text,
                                        palette.stopped_fill,
                                        palette.stopped_fill,
                                    );
                                }
                            });
                            ui.label(
                                RichText::new(format!(
                                    "{} · {} · {}",
                                    image.short_id(),
                                    image.size,
                                    image.created_since
                                ))
                                .monospace()
                                .size(12.0)
                                .color(palette.text_secondary),
                            );
                        },
                    );
                });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn render_volume_row(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile: &ColimaProfile,
    vol: &DockerVolume,
    is_in_flight: bool,
    is_selected: bool,
    image_store: &Arc<ImageStore>,
    active_modal: &mut Option<ActiveModal>,
) {
    hover_row(ui, palette, 10, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(BUTTON_HEIGHT);
                ui.spacing_mut().item_spacing.x = 10.0;
                selection_checkbox(ui, palette, &vol.name, is_selected, !is_in_flight, |checked| {
                    let mut st = image_store.state();
                    if checked {
                        st.selected_volume_names.insert(vol.name.clone());
                    } else {
                        st.selected_volume_names.remove(&vol.name);
                    }
                });
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_in_flight {
                        ui.spinner();
                    } else if destructive_icon_button(
                        ui,
                        palette,
                        UiIcon::Trash,
                        &format!("Remove volume {}", vol.name),
                        true,
                    )
                    .clicked()
                    {
                        *active_modal = Some(ActiveModal::ConfirmDestructive(
                            DestructiveConfirmation::standard(
                                format!("Remove volume {}?", vol.name),
                                format!(
                                    "All data stored in volume '{}' on profile '{}' will be permanently deleted. A volume still used by a container cannot be removed.",
                                    vol.name, profile.name
                                ),
                                "Remove",
                                DestructiveActionKind::RemoveVolume(vol.name.clone()),
                            ),
                        ));
                    }

                    copy_button(ui, palette, ("vol_copy", &vol.name), "Copy", &vol.name);

                    let rem_w = ui.available_width().max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(rem_w, ui.available_height()),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let name_w = (ui.available_width() * 0.62).max(90.0);
                            ui.allocate_ui(Vec2::new(name_w, 20.0), |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&vol.name)
                                            .monospace()
                                            .size(13.0)
                                            .color(palette.text_primary),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&vol.name);
                            });
                            meta_chip(ui, palette, &vol.driver, true, Some(palette.disk_tint));
                            if vol.in_use {
                                status_pill(
                                    ui,
                                    "In use",
                                    palette.running_text,
                                    palette.running_fill,
                                    palette.running_fill,
                                );
                            }
                        },
                    );
                });
            });
        });
}

/// List row with a hover fill. The background slot is reserved before the content is laid out,
/// so the fill matches this frame's pointer instead of trailing by one frame.
fn hover_row(ui: &mut Ui, palette: &ColimaPalette, margin_y: i8, add_contents: impl FnOnce(&mut Ui)) {
    let bg = ui.painter().add(egui::Shape::Noop);
    let rect = Frame::new()
        .inner_margin(Margin::symmetric(0, margin_y))
        .show(ui, add_contents)
        .response
        .rect;
    if ui.rect_contains_pointer(rect) {
        ui.painter().set(
            bg,
            egui::epaint::RectShape::filled(
                rect.expand2(Vec2::new(8.0, 0.0)),
                CornerRadius::same(ColimaMetrics::TILE_RADIUS),
                palette.surface_hover.gamma_multiply(0.65),
            ),
        );
    }
}

/// Disabled while an action runs on the row, so a bulk remove never counts a busy item.
fn selection_checkbox(
    ui: &mut Ui,
    palette: &ColimaPalette,
    name: &str,
    selected: bool,
    enabled: bool,
    on_change: impl FnOnce(bool),
) {
    let mut checked = selected;
    let label = format!("Select {name}");
    let check = styled_checkbox(ui, palette, &mut checked, "", &label, enabled);
    if check.changed() {
        on_change(checked);
    }
}

/// "3", or "2 of 3" while a filter is active.
fn count_label(shown: usize, total: usize, filtered: bool) -> String {
    if filtered {
        format!("{shown} of {total}")
    } else {
        total.to_string()
    }
}

/// Describes the active filters, e.g. `No unused images match "redis".`
fn no_match_message(noun: &str, search: &str, usage: UsageFilter) -> String {
    let usage = match usage {
        UsageFilter::All => String::new(),
        filter => format!("{} ", filter.label().to_lowercase()),
    };
    match search.trim() {
        "" => format!("No {usage}{noun}."),
        query => format!("No {usage}{noun} match \"{query}\"."),
    }
}

/// The first five names, then "and N more".
fn name_list(names: Vec<String>) -> String {
    let more = names.len().saturating_sub(5);
    let shown = names.into_iter().take(5).collect::<Vec<_>>().join(", ");
    if more == 0 {
        shown
    } else {
        format!("{shown} and {more} more")
    }
}

/// Bulk deletes ask for a plain confirmation, or the profile name when more than 5 items are selected.
fn bulk_confirmation(
    title: String,
    message: String,
    count: usize,
    profile_name: &str,
    action: DestructiveActionKind,
) -> DestructiveConfirmation {
    let label = format!("Remove {count}");
    if count > 5 {
        DestructiveConfirmation::strong(
            title,
            format!("{message} Removing more than 5 items requires typing the profile name '{profile_name}'."),
            profile_name.to_string(),
            label,
            action,
        )
    } else {
        DestructiveConfirmation::standard(title, message, label, action)
    }
}

/// Usage filter, select-all toggle and "Remove (N)" button above a list.
/// Sets `bulk_clicked` to `Some(true)` when the bulk remove button is pressed.
#[allow(clippy::too_many_arguments)]
fn list_toolbar(
    ui: &mut Ui,
    palette: &ColimaPalette,
    filter: &mut UsageFilter,
    show_usage_filter: bool,
    visible_keys: &[String],
    selected: &std::collections::HashSet<String>,
    set_selected: impl FnOnce(std::collections::HashSet<String>),
    bulk_clicked: &mut Option<bool>,
) {
    ui.horizontal(|ui| {
        ui.set_min_height(BUTTON_HEIGHT);
        ui.spacing_mut().item_spacing.x = 10.0;
        if show_usage_filter {
            segmented_control(ui, palette, &UsageFilter::ALL, filter, |f| f.label());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
            if !selected.is_empty() {
                let label = format!("Remove ({})", selected.len());
                if destructive_button_enabled(ui, palette, &label, true, true).clicked() {
                    *bulk_clicked = Some(true);
                }
            }
            if !visible_keys.is_empty() {
                let all_selected = visible_keys.iter().all(|k| selected.contains(k));
                let label = if all_selected { "Deselect all" } else { "Select all" };
                if secondary_button_enabled(ui, palette, label, true).clicked() {
                    let mut next = selected.clone();
                    if all_selected {
                        for k in visible_keys {
                            next.remove(k);
                        }
                    } else {
                        next.extend(visible_keys.iter().cloned());
                    }
                    set_selected(next);
                }
            }
        });
    });
    ui.add_space(12.0);
}
