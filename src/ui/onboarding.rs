use std::sync::{Arc, Mutex};

use egui::{Align, Layout, RichText, TextEdit, Ui};

use crate::core::settings::AppSettings;
use crate::core::theme::{ColimaPalette, Weight};
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::{
    brand_mark, caption_text, colima_card, command_preview_box, heading_text, meta_chip,
    primary_button,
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
                ui.collapsing("Optional: set the colima binary path", |ui| {
                    ui_state.show_custom_path = true;
                    let mut colima_override = {
                        let guard = settings.lock().expect("settings lock");
                        guard.data.colima_path_override.clone()
                    };
                    let label = ui.label(caption_text("COLIMA BINARY PATH", palette.text_secondary));
                    let resp = ui
                        .add(
                            TextEdit::singleline(&mut colima_override)
                                .hint_text("/opt/homebrew/bin/colima")
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY),
                        )
                        .labelled_by(label.id);
                    if resp.changed() {
                        settings
                            .lock()
                            .expect("settings lock")
                            .set_colima_path_override(colima_override);
                    }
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

                ui.add_space(26.0);
                ui.horizontal(|ui| {
                    step_header(ui, palette, "3", "Verify installation");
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
