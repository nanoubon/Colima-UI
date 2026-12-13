use std::sync::{Arc, Mutex};

use egui::{Align, Layout, RichText, TextEdit, Ui};

use crate::core::settings::AppSettings;
use crate::core::theme::ColimaPalette;
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::heading_text;
use crate::ui::components::{
    brand_mark, colima_card, command_preview_box, meta_chip, primary_button,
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
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        colima_card(ui, palette, 24, Some(palette.accent), |ui| {
            ui.set_max_width(540.0);

            ui.horizontal(|ui| {
                brand_mark(ui, palette, 52.0);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        heading_text("Welcome to Colima UI")
                            .size(20.0)
                            .strong()
                            .color(palette.text_primary),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Install Colima and Docker CLI via Homebrew to provision Linux containers on macOS.",
                            )
                            .size(13.0)
                            .color(palette.text_secondary),
                        )
                        .wrap(),
                    );
                });
            });

            ui.add_space(14.0);
            step_header(ui, palette, "1", "Install Colima & Docker CLI");
            ui.add_space(6.0);
            command_preview_box(ui, palette, "brew install colima docker");

            ui.add_space(14.0);
            ui.collapsing("2. Custom Binary Path (Optional)", |ui| {
                ui_state.show_custom_path = true;
                let mut colima_override = {
                    let guard = settings.lock().expect("settings lock");
                    guard.data.colima_path_override.clone()
                };
                ui.label(
                    RichText::new("Colima binary path")
                        .size(12.0)
                        .strong()
                        .color(palette.text_primary),
                );
                let resp = ui.add(
                    TextEdit::singleline(&mut colima_override)
                        .hint_text("/opt/homebrew/bin/colima")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY),
                );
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
                        .size(11.5)
                        .color(palette.text_secondary),
                    )
                    .wrap(),
                );
            });

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                step_header(ui, palette, "3", "Verify installation when ready");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
}

fn step_header(ui: &mut Ui, palette: &ColimaPalette, number: &str, title: &str) {
    ui.horizontal(|ui| {
        meta_chip(ui, palette, number, true, Some(palette.accent));
        ui.label(
            heading_text(title)
                .strong()
                .size(13.5)
                .color(palette.text_primary),
        );
    });
}
