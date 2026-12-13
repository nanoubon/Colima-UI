use std::sync::{Arc, Mutex};

use egui::{Align, ComboBox, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui};

use crate::core::format::format_bytes_binary;
use crate::core::settings::AppSettings;
use crate::core::theme::ColimaPalette;
use crate::models::container::Container;
use crate::models::profile::ColimaProfile;
use crate::models::profile_create::HostCapabilities;
use crate::stores::profile_store::{ProfileStore, SidebarSelection};
use crate::ui::components::{
    brand_mark, colima_card, destructive_button, empty_state, meta_chip, notice_banner,
    primary_button, profile_status_badge, secondary_button, NoticeKind,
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

    // Header
    Frame::new()
        .fill(palette.surface)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                brand_mark(ui, palette, 32.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Colima UI").strong().size(14.5));
                        if running_count > 0 {
                            meta_chip(
                                ui,
                                palette,
                                &format!("{running_count} active"),
                                true,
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
                        .monospace()
                        .size(11.0)
                        .color(palette.text_secondary),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, palette, "↻").clicked() {
                        let store = Arc::clone(profile_store);
                        rt.spawn(async move { store.refresh(false).await });
                    }
                    let mode_label = settings
                        .lock()
                        .expect("settings lock")
                        .data
                        .appearance_mode
                        .label();
                    if secondary_button(ui, palette, mode_label).clicked() {
                        let mut guard = settings.lock().expect("settings lock");
                        let next = guard.data.appearance_mode.cycle_next();
                        guard.set_appearance_mode(next);
                    }
                });
            });
        });

    ui.separator();

    if let Some(err) = last_error {
        Frame::new().inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
            if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
                profile_store.dismiss_error();
            }
        });
    }

    // Footer pinned at bottom
    egui::Panel::bottom("menubar_popover_footer")
        .frame(
            Frame::new()
                .fill(palette.surface)
                .inner_margin(Margin::symmetric(12, 10)),
        )
        .show(ui, |ui| {
            if !docker_contexts.is_empty() {
                let current_name = docker_contexts
                    .iter()
                    .find(|c| c.current)
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                let mut selected = current_name.clone();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Docker context")
                            .size(11.5)
                            .color(palette.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ComboBox::from_id_salt("popover_docker_context")
                            .selected_text(&selected)
                            .width(160.0)
                            .show_ui(ui, |ui| {
                                for ctx in &docker_contexts {
                                    ui.selectable_value(&mut selected, ctx.name.clone(), &ctx.name);
                                }
                            });
                    });
                });
                if selected != current_name && !selected.is_empty() {
                    let store = Arc::clone(profile_store);
                    rt.spawn(async move { store.select_docker_context(&selected).await });
                }
                ui.add_space(6.0);
            }

            ui.horizontal(|ui| {
                if secondary_button(ui, palette, "+ New profile…").clicked() {
                    intent = PopoverIntent::OpenNewProfile;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if destructive_button(ui, palette, "Quit", false).clicked() {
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
        Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
            if profiles.is_empty() {
                empty_state(
                    ui,
                    palette,
                    "VM",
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
                    ui.add_space(10.0);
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

    colima_card(
        ui,
        palette,
        12,
        if profile.is_running() {
            Some(palette.running_dot)
        } else {
            None
        },
        |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&profile.name).strong().size(14.0));
                profile_status_badge(ui, palette, profile.status);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if profile.is_running() {
                        if ui
                            .add_enabled(
                                !is_in_flight,
                                egui::Button::new(
                                    RichText::new("Stop")
                                        .strong()
                                        .color(palette.destructive),
                                )
                                .fill(palette.destructive_fill),
                            )
                            .clicked()
                        {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.stop(&pname).await });
                        }
                        if ui
                            .add_enabled(!is_in_flight, egui::Button::new("↻"))
                            .clicked()
                        {
                            let store = Arc::clone(profile_store);
                            let pname = profile.name.clone();
                            rt.spawn(async move { store.restart(&pname).await });
                        }
                    } else if ui
                        .add_enabled(
                            !is_in_flight,
                            egui::Button::new(
                                RichText::new("Start")
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(palette.accent),
                        )
                        .clicked()
                    {
                        let store = Arc::clone(profile_store);
                        let pname = profile.name.clone();
                        rt.spawn(async move { store.start(&pname).await });
                    }

                    if is_in_flight {
                        ui.spinner();
                    }
                });
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let runtime = status
                    .and_then(|s| s.runtime.as_deref())
                    .or(profile.runtime.as_deref());
                let raw_arch = status
                    .and_then(|s| s.arch.as_deref())
                    .or(profile.arch.as_deref());
                let short_arch = raw_arch.map(|a| if a == "aarch64" { "arm64" } else { a });
                if let (Some(rt_name), Some(arch)) = (runtime, short_arch) {
                    meta_chip(ui, palette, &format!("{rt_name} · {arch}"), false, None);
                } else if let Some(rt_name) = runtime {
                    meta_chip(ui, palette, rt_name, false, None);
                }

                let cpus = status.and_then(|s| s.cpu).or(profile.cpus);
                let mem = status
                    .and_then(|s| s.memory)
                    .or(profile.memory)
                    .map(format_bytes_binary);
                match (cpus, mem) {
                    (Some(c), Some(m)) => meta_chip(ui, palette, &format!("{c}C · {m}"), false, None),
                    (Some(c), None) => meta_chip(ui, palette, &format!("{c}C"), false, None),
                    (None, Some(m)) => meta_chip(ui, palette, &m, false, None),
                    (None, None) => {}
                }

                if let Some(disk) = status
                    .and_then(|s| s.disk)
                    .or(profile.disk)
                    .map(format_bytes_binary)
                {
                    meta_chip(ui, palette, &disk, false, None);
                }

                if status
                    .and_then(|s| s.kubernetes)
                    .or(profile.kubernetes)
                    == Some(true)
                {
                    meta_chip(ui, palette, "K8s", false, Some(palette.accent));
                }
            });

            if profile.is_running() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("CONTAINERS")
                            .size(10.5)
                            .strong()
                            .color(palette.text_secondary),
                    );
                    meta_chip(
                        ui,
                        palette,
                        &format!("{} running", running_containers.len()),
                        true,
                        None,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.link("Show all ›").clicked() {
                            profile_store.state().sidebar_selection =
                                Some(SidebarSelection::Containers(profile.name.clone()));
                            intent = Some(PopoverIntent::OpenContainers(profile.name.clone()));
                        }
                    });
                });

                if running_containers.is_empty() {
                    ui.label(
                        RichText::new("No running containers")
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                } else {
                    Frame::new()
                        .fill(palette.surface_inset)
                        .stroke(Stroke::new(1.0, palette.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(Margin::same(6))
                        .show(ui, |ui| {
                            for container in running_containers.iter().take(5) {
                                let is_stopping = profile_store
                                    .state()
                                    .is_popover_container_in_flight(&container.id, &profile.name);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("●")
                                            .size(9.0)
                                            .color(palette.running_dot),
                                    );
                                    ui.label(
                                        RichText::new(container.display_name())
                                            .strong()
                                            .size(12.0),
                                    );
                                    for port in container.published_ports.iter().take(2) {
                                        if let Some(url) = port.browser_url()
                                            && ui.small_button(format!("{} ↗", port.label())).clicked()
                                        {
                                            let _ = open::that(&url);
                                        }
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if is_stopping {
                                            ui.spinner();
                                        } else if destructive_button(ui, palette, "Stop", false)
                                            .clicked()
                                        {
                                            let store = Arc::clone(profile_store);
                                            let cid = container.id.clone();
                                            let pname = profile.name.clone();
                                            rt.spawn(async move {
                                                store.stop_popover_container(&cid, &pname).await;
                                            });
                                        }
                                    });
                                });
                            }
                        });
                }
            }
        },
    );

    intent
}
