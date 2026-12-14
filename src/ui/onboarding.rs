use std::sync::{Arc, Mutex};

use egui::{Align, CornerRadius, CursorIcon, Frame, Layout, Margin, RichText, Sense, Ui, Vec2};

use crate::core::settings::AppSettings;
use crate::core::theme::{ColimaMetrics, ColimaPalette, Weight};
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::{
    brand_mark, caption_text, colima_card, command_preview_box, heading_text, meta_chip,
    paint_focus_ring, paint_icon, primary_button, styled_text_input, UiIcon,
};

#[derive(Default)]
pub struct OnboardingUiState {
    pub show_custom_path: bool,
}

pub fn render_onboarding(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile_store: &Arc<ProfileStore>,
    settings: &Arc<Mutex<AppSettings>>,
    ui_state: &mut OnboardingUiState,
    rt: &tokio::runtime::Handle,
) {
    // The caller's canvas frame shrinks to its content; claim the space so the canvas fills the page.
    ui.set_min_size(ui.available_size());
    let width = ui.available_width().min(640.0);
    let side = ((ui.available_width() - width) / 2.0).max(0.0);
    ui.add_space(ui.available_height().min(1000.0) * 0.08);
    ui.horizontal(|ui| {
        ui.add_space(side);
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                brand_mark(ui, palette, 52.0);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(heading_text("Welcome to Colima UI").size(28.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Install Colima and Docker CLI via Homebrew to provision Linux containers on macOS.",
                            )
                            .size(14.0)
                            .color(palette.text_secondary),
                        )
                        .wrap(),
                    );
                });
            });

            ui.add_space(26.0);
            colima_card(ui, palette, 26, None, |ui| {
                ui.set_width(ui.available_width());
                step_header(ui, palette, "1", "Install Colima & Docker CLI");
                ui.add_space(12.0);
                command_preview_box(ui, palette, "brew install colima docker");

                ui.add_space(26.0);
                step_header(ui, palette, "2", "Custom Binary Path");
                ui.add_space(8.0);
                let toggle_label = "Optional: set a custom colima binary path";
                let (toggle_rect, toggle_resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 32.0),
                    Sense::click(),
                );
                if toggle_resp.hovered() {
                    ui.painter().rect_filled(
                        toggle_rect,
                        CornerRadius::same(ColimaMetrics::TILE_RADIUS),
                        palette.surface_hover,
                    );
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                paint_focus_ring(ui, palette, toggle_rect, &toggle_resp, ColimaMetrics::TILE_RADIUS);
                toggle_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, toggle_label)
                });
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(toggle_rect.shrink2(Vec2::new(8.0, 0.0))),
                    |ui| {
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            let icon = if ui_state.show_custom_path {
                                UiIcon::ChevronDown
                            } else {
                                UiIcon::ChevronRight
                            };
                            paint_icon(ui.painter(), icon_rect, icon, palette.text_secondary);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(toggle_label)
                                        .size(14.0)
                                        .family(Weight::Medium.family())
                                        .color(palette.text_primary),
                                )
                                .selectable(false),
                            );
                        });
                    },
                );
                if toggle_resp.clicked() {
                    ui_state.show_custom_path = !ui_state.show_custom_path;
                }

                if ui_state.show_custom_path {
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(palette.surface_inset)
                        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
                        .inner_margin(Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let mut colima_override = {
                                let guard = settings.lock().expect("settings lock");
                                guard.data.colima_path_override.clone()
                            };
                            let label =
                                ui.label(caption_text("COLIMA BINARY PATH", palette.text_secondary));
                            ui.add_space(6.0);
                            let resp = styled_text_input(
                                ui,
                                palette,
                                &mut colima_override,
                                "/opt/homebrew/bin/colima",
                                f32::INFINITY,
                                true,
                            )
                            .labelled_by(label.id);
                            if resp.changed() {
                                settings
                                    .lock()
                                    .expect("settings lock")
                                    .set_colima_path_override(colima_override);
                            }
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "Leave empty to search default Homebrew paths (/opt/homebrew/bin, /usr/local/bin).",
                                    )
                                    .size(13.0)
                                    .color(palette.text_secondary),
                                )
                                .wrap(),
                            );
                        });
                }

                ui.add_space(26.0);
                ui.horizontal(|ui| {
                    step_header(ui, palette, "3", "Ready to verify");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().button_padding = egui::vec2(20.0, 6.0);
                        if primary_button(ui, palette, "Verify Installation").clicked() {
                            let store = Arc::clone(profile_store);
                            rt.spawn(async move {
                                store.refresh(false).await;
                            });
                        }
                    });
                });
            });
        });
    });
}

fn step_header(ui: &mut Ui, palette: &ColimaPalette, number: &str, title: &str) {
    ui.horizontal(|ui| {
        meta_chip(ui, palette, number, true, Some(palette.accent));
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .size(18.0)
                .family(Weight::SemiBold.family())
                .color(palette.text_primary),
        );
    });
}
