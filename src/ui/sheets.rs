use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

use egui::{
    Align, ComboBox, CornerRadius, CursorIcon, Frame, Grid, Key, Layout, Margin,
    Order, Response, RichText, ScrollArea, Sense, Stroke, Ui, Vec2, Window,
};

use crate::core::settings::{AppSettings, AppearanceMode};
use crate::core::theme::{mono_semibold_family, ColimaMetrics, ColimaPalette, Weight};
use crate::models::container::{
    ContainerEnvVar, EnvVarEntry, PortMappingEntry, RestartPolicy, RunContainerConfig,
    VolumeMountEntry,
};
use crate::models::image::DockerImage;
use crate::models::profile_create::{
    ContainerRuntime, HostCapabilities, ProfileCreateConfig, ProfileValidationError,
    VMArchitecture, VMType,
};
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::ProfileStore;
use crate::ui::components::{
    brand_mark, caption_text, command_preview_box, destructive_button_enabled,
    destructive_icon_button, meta_chip, notice_banner, paint_focus_ring, paint_icon,
    primary_button, primary_button_enabled, secondary_button, section_header, segmented_control,
    stepper_u32, styled_checkbox, styled_text_input, NoticeKind, UiIcon,
};

#[derive(Clone)]
pub enum DestructiveActionKind {
    DeleteProfile(String),
    KillContainer { id: String },
    RemoveContainer { id: String, force: bool },
    RemoveContainerGroup(crate::stores::container_store::ContainerGroup),
    BulkRemoveSelectedContainers,
    PruneContainers,
    RemoveImage { reference: String, force: bool },
    PruneDanglingImages,
    PruneAllUnusedImages,
    RemoveVolume(String),
    BulkRemoveSelectedImages,
    BulkRemoveSelectedVolumes,
    PruneVolumes,
}

#[derive(Clone)]
pub struct DestructiveConfirmation {
    pub title: String,
    pub message: String,
    pub required_text: Option<String>,
    pub confirm_label: String,
    pub action: DestructiveActionKind,
    pub typed_text: String,
}

impl DestructiveConfirmation {
    pub fn standard(
        title: impl Into<String>,
        message: impl Into<String>,
        confirm_label: impl Into<String>,
        action: DestructiveActionKind,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            required_text: None,
            confirm_label: confirm_label.into(),
            action,
            typed_text: String::new(),
        }
    }

    pub fn strong(
        title: impl Into<String>,
        message: impl Into<String>,
        required_text: impl Into<String>,
        confirm_label: impl Into<String>,
        action: DestructiveActionKind,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            required_text: Some(required_text.into()),
            confirm_label: confirm_label.into(),
            action,
            typed_text: String::new(),
        }
    }

    pub fn can_confirm(&self) -> bool {
        match &self.required_text {
            Some(required) => &self.typed_text == required,
            None => true,
        }
    }
}

#[derive(Default)]
pub struct NewProfileSheetState {
    pub config: ProfileCreateConfig,
    pub has_edited_name: bool,
    pub attempted_submit: bool,
}

pub struct RunContainerSheetState {
    pub config: RunContainerConfig,
    pub context_name: Option<String>,
    pub is_submitting: bool,
}

pub struct TagImageSheetState {
    pub image: DockerImage,
    pub target_reference: String,
    pub is_submitting: bool,
}

pub struct ImageInspectSheetState {
    pub image: DockerImage,
    pub revealed_env_indices: HashSet<usize>,
}

pub enum ActiveModal {
    NewProfile(NewProfileSheetState),
    RunContainer(RunContainerSheetState),
    TagImage(TagImageSheetState),
    ImageInspect(ImageInspectSheetState),
    ConfirmDestructive(DestructiveConfirmation),
    Settings,
    QuitGuard,
}

#[allow(clippy::too_many_arguments)]
pub fn render_active_modal(
    ctx: &egui::Context,
    palette: &ColimaPalette,
    modal: &mut Option<ActiveModal>,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    settings: &Arc<Mutex<AppSettings>>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
    confirm_quit: &mut bool,
) {
    if modal.is_none() {
        return;
    }

    let screen = ctx.content_rect();
    let mut scrim_clicked = false;
    let scrim_layer = egui::Area::new(egui::Id::NULL.with("colima_modal_scrim"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::CLICK); // not FOCUSABLE: the backdrop must not take a Tab stop
            ui.painter().rect_filled(rect, 0.0, palette.scrim);
            if resp.clicked() {
                scrim_clicked = true;
            }
        })
        .response
        .layer_id;
    // The page under the scrim takes no input or Tab focus, so Tab cycles inside the sheet.
    ctx.memory_mut(|m| m.set_modal_layer(scrim_layer));

    // Escape closes an open ComboBox first, and the sheet only on the next press.
    let escape_pressed = !egui::Popup::is_any_open(ctx) && ctx.input(|i| i.key_pressed(Key::Escape));
    // A stray click beside a form must not throw away what was typed.
    let is_form = matches!(
        modal,
        Some(ActiveModal::NewProfile(_) | ActiveModal::RunContainer(_) | ActiveModal::TagImage(_))
    );
    let modal_stroke = Stroke::new(
        1.0,
        if palette.is_dark {
            palette.border_strong
        } else {
            palette.border
        },
    );
    let modal_frame = Frame::new()
        .fill(palette.surface)
        .stroke(modal_stroke)
        .corner_radius(CornerRadius::same(ColimaMetrics::CARD_RADIUS))
        .inner_margin(Margin::same(26))
        .shadow(ctx.global_style().visuals.window_shadow);
    let mut close_modal = escape_pressed || (scrim_clicked && !is_form);

    let win_resp = match modal {
        Some(ActiveModal::NewProfile(state)) => show_sheet(ctx, modal_frame, "New Colima Profile", 600.0, false, |ui| {
            if render_new_profile_sheet(ui, palette, state, profile_store, host, rt) {
                close_modal = true;
            }
        }),
        Some(ActiveModal::RunContainer(state)) => show_sheet(ctx, modal_frame, "Run Container", 600.0, false, |ui| {
            if render_run_container_sheet(ui, palette, state, image_store, container_store, rt) {
                close_modal = true;
            }
        }),
        Some(ActiveModal::TagImage(state)) => show_sheet(ctx, modal_frame, "Tag Image", 480.0, false, |ui| {
            if render_tag_image_sheet(ui, palette, state, image_store, rt) {
                close_modal = true;
            }
        }),
        Some(ActiveModal::ImageInspect(state)) => show_sheet(ctx, modal_frame, "Inspect & Layer History", 640.0, true, |ui| {
            if render_image_inspect_sheet(ui, palette, state, image_store) {
                close_modal = true;
            }
        }),
        Some(ActiveModal::ConfirmDestructive(conf)) => {
            let mut confirmed = false;
            let title = conf.title.clone();
            let resp = show_sheet(ctx, modal_frame, &title, 460.0, false, |ui| {
                let (close, do_confirm) = render_confirm_destructive_sheet(ui, palette, conf);
                if close {
                    close_modal = true;
                }
                confirmed = do_confirm;
            });
            if confirmed {
                execute_destructive_action(
                    conf.action.clone(),
                    profile_store,
                    container_store,
                    image_store,
                    rt,
                );
                close_modal = true;
            }
            resp
        }
        Some(ActiveModal::Settings) => show_sheet(ctx, modal_frame, "Settings", 520.0, false, |ui| {
            if render_settings_sheet(ui, palette, profile_store, settings, rt) {
                close_modal = true;
            }
        }),
        Some(ActiveModal::QuitGuard) => show_sheet(ctx, modal_frame, "Operations Still Running", 460.0, false, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "One or more Colima, container, or image operations are currently in progress. Keep Colima UI running in the background to let them finish, or quit anyway?",
                    )
                    .size(14.0)
                    .color(palette.text_secondary),
                )
                .wrap(),
            );
            sheet_footer(ui, |ui| {
                if primary_button(ui, palette, "Continue in Background").clicked() {
                    close_modal = true;
                }
                if destructive_button_enabled(ui, palette, "Quit Anyway", true, true).clicked() {
                    *confirm_quit = true;
                    close_modal = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        }),
        None => None,
    };

    if let Some(layer_id) = win_resp {
        ctx.move_to_top(layer_id);
    }

    if close_modal {
        *modal = None;
    }
}

/// Borderless sheet with the title drawn in the content (egui's title bar is a grey strip).
/// A resizable sheet starts `width` wide; a fixed one is exactly `width` wide and sized to fit.
fn show_sheet(
    ctx: &egui::Context,
    frame: Frame,
    title: &str,
    width: f32,
    resizable: bool,
    add_contents: impl FnOnce(&mut Ui),
) -> Option<egui::LayerId> {
    let window = Window::new(title)
        .title_bar(false)
        .collapsible(false)
        .frame(frame)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO);
    let window = if resizable {
        window.resizable(true).default_size(Vec2::new(width, 640.0))
    } else {
        window.resizable(false).auto_sized()
    };
    window
        .show(ctx, |ui| {
            if just_opened(ui)
                && let Some(id) = ctx.memory(|m| m.focused())
            {
                // Focus left on the page behind would swallow Tab and Enter.
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            if !resizable {
                ui.set_width(width);
            }
            ui.label(RichText::new(title).size(20.0).family(Weight::SemiBold.family()));
            ui.add_space(16.0);
            add_contents(ui);
        })
        .map(|ir| ir.response.layer_id)
}

/// True on the first frame a sheet is shown.
fn just_opened(ui: &Ui) -> bool {
    !ui.ctx().memory(|m| m.areas().visible_last_frame(&ui.layer_id()))
}

/// Gives the sheet's first field keyboard focus when the sheet opens.
fn focus_on_open(ui: &Ui, field: &Response) {
    if just_opened(ui) {
        field.request_focus();
    }
}

/// The New Profile input a validation error is shown under.
#[derive(PartialEq)]
enum ProfileField {
    Name,
    Cpu,
    Memory,
    Disk,
    Rosetta,
}

fn profile_field(err: &ProfileValidationError) -> ProfileField {
    match err {
        ProfileValidationError::EmptyName
        | ProfileValidationError::InvalidNameFormat
        | ProfileValidationError::DuplicateName(_) => ProfileField::Name,
        ProfileValidationError::InvalidCPU { .. } => ProfileField::Cpu,
        ProfileValidationError::InvalidMemory { .. } => ProfileField::Memory,
        ProfileValidationError::InvalidDisk { .. } => ProfileField::Disk,
        ProfileValidationError::RosettaRequiresVZ
        | ProfileValidationError::RosettaRequiresAppleSilicon => ProfileField::Rosetta,
    }
}

fn field_errors(ui: &mut Ui, palette: &ColimaPalette, errors: &[&ProfileValidationError], field: ProfileField) {
    for err in errors.iter().filter(|e| profile_field(e) == field) {
        ui.label(RichText::new(err.to_string()).size(13.0).color(palette.destructive));
    }
}

/// Grid row under a field holding its errors; adds no row while the field is valid.
fn error_row(ui: &mut Ui, palette: &ColimaPalette, errors: &[&ProfileValidationError], field: ProfileField) {
    if errors.iter().any(|e| profile_field(e) == field) {
        ui.allocate_space(Vec2::ZERO);
        ui.vertical(|ui| field_errors(ui, palette, errors, field));
        ui.end_row();
    }
}

/// Result slot of the Run/Tag submission in flight: `true` once it succeeded, `false` once it failed.
/// Each submission installs a fresh slot, so a task from a sheet the user already closed can't close a later one.
type SubmissionSlot = Arc<OnceLock<bool>>;

fn submission_id() -> egui::Id {
    egui::Id::unique("colima_sheet_submission")
}

fn start_submission(ctx: &egui::Context) -> SubmissionSlot {
    let slot = SubmissionSlot::default();
    ctx.data_mut(|d| d.insert_temp(submission_id(), Arc::clone(&slot)));
    slot
}

fn submission_result(ctx: &egui::Context) -> Option<bool> {
    ctx.data(|d| d.get_temp::<SubmissionSlot>(submission_id()))
        .and_then(|slot| slot.get().copied())
}

fn finish_submission(slot: &SubmissionSlot, ctx: &egui::Context, succeeded: bool) {
    let _ = slot.set(succeeded);
    ctx.request_repaint();
}

/// Right-aligned footer buttons, laid out right to left (primary first).
fn sheet_footer(ui: &mut Ui, add_buttons: impl FnOnce(&mut Ui)) {
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.spacing_mut().button_padding = Vec2::new(20.0, 6.0);
            add_buttons(ui);
        });
    });
}

/// Read-only value group on the sheet: the mockup's inset tile.
fn inset_group<R>(ui: &mut Ui, palette: &ColimaPalette, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(palette.surface_inset)
        .corner_radius(CornerRadius::same(ColimaMetrics::TILE_RADIUS))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

/// Section title (15 SemiBold, under the 20pt sheet title) with optional right-aligned controls, spaced like the mockup cards.
fn sheet_section(ui: &mut Ui, palette: &ColimaPalette, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.add_space(22.0);
    section_header(ui, palette, title, right);
    ui.add_space(10.0);
}

/// Scroll cap for a form sheet's body: the window height minus the sheet's title, preview and footer.
fn sheet_scroll_height(ui: &Ui) -> f32 {
    (ui.ctx().content_rect().height() - 360.0).max(200.0)
}

fn command_preview(ui: &mut Ui, palette: &ColimaPalette, command: &str) {
    ui.add_space(22.0);
    ui.label(caption_text("COMMAND PREVIEW", palette.text_secondary));
    ui.add_space(6.0);
    command_preview_box(ui, palette, command);
}

fn execute_destructive_action(
    action: DestructiveActionKind,
    profile_store: &Arc<ProfileStore>,
    container_store: &Arc<ContainerStore>,
    image_store: &Arc<ImageStore>,
    rt: &tokio::runtime::Handle,
) {
    match action {
        DestructiveActionKind::DeleteProfile(name) => {
            let store = Arc::clone(profile_store);
            rt.spawn(async move { store.delete(&name).await });
        }
        DestructiveActionKind::KillContainer { id } => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.kill(&id).await });
        }
        DestructiveActionKind::RemoveContainer { id, force } => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove(&id, force).await });
        }
        DestructiveActionKind::RemoveContainerGroup(group) => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove_group(&group).await });
        }
        DestructiveActionKind::BulkRemoveSelectedContainers => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.remove_selected().await });
        }
        DestructiveActionKind::PruneContainers => {
            let store = Arc::clone(container_store);
            rt.spawn(async move { store.prune_containers().await });
        }
        DestructiveActionKind::RemoveImage { reference, force } => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove(&reference, force).await });
        }
        DestructiveActionKind::PruneDanglingImages => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_dangling().await });
        }
        DestructiveActionKind::PruneAllUnusedImages => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_unused().await });
        }
        DestructiveActionKind::RemoveVolume(name) => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove_volume(&name).await });
        }
        DestructiveActionKind::BulkRemoveSelectedImages => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove_selected_images().await });
        }
        DestructiveActionKind::BulkRemoveSelectedVolumes => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.remove_selected_volumes().await });
        }
        DestructiveActionKind::PruneVolumes => {
            let store = Arc::clone(image_store);
            rt.spawn(async move { store.prune_volumes().await });
        }
    }
}

pub fn render_new_profile_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut NewProfileSheetState,
    profile_store: &Arc<ProfileStore>,
    host: HostCapabilities,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;

    let (existing_names, is_in_flight) = {
        let st = profile_store.state();
        let names: HashSet<String> = st.profiles.iter().map(|p| p.name.clone()).collect();
        let in_flight = st.is_in_flight(&state.config.name);
        (names, in_flight)
    };

    let all_errors = state.config.validate(&existing_names, host);
    let visible_errors: Vec<&ProfileValidationError> = all_errors
        .iter()
        .filter(|err| {
            if matches!(err, ProfileValidationError::EmptyName) {
                state.has_edited_name || state.attempted_submit
            } else {
                true
            }
        })
        .collect();

    let mut enter_submitted = false;
    ScrollArea::vertical().max_height(sheet_scroll_height(ui)).show(ui, |ui| {
        ui.label(caption_text("QUICK PRESETS", palette.text_secondary));
        ui.add_space(8.0);
        let presets = [
            ("Lightweight", "2C · 2G", 2, 2, 40, false),
            ("Standard", "4C · 4G", 4.min(host.max_cpu()), 4.min(host.max_memory_gb()), 60, false),
            ("Power Dev", "6C · 8G", 6.min(host.max_cpu()), 8.min(host.max_memory_gb()), 100, false),
            ("K8s Lab", "4C · 8G · K8s", 4.min(host.max_cpu()), 8.min(host.max_memory_gb()), 80, true),
        ];

        ui.columns(4, |cols| {
            for (idx, (title, sub, cpu, mem, disk, k8s)) in presets.iter().enumerate() {
                let selected = state.config.cpu == *cpu
                    && state.config.memory_gb == *mem
                    && state.config.disk_gb == *disk
                    && state.config.kubernetes == *k8s;
                let w = cols[idx].available_width().max(100.0);
                let (rect, resp) = cols[idx].allocate_exact_size(Vec2::new(w, 60.0), Sense::click());
                let fill = if selected {
                    palette
                        .accent
                        .gamma_multiply(if palette.is_dark { 0.14 } else { 0.08 })
                } else if resp.hovered() {
                    palette.surface_hover
                } else {
                    palette.surface_inset
                };
                let radius = CornerRadius::same(ColimaMetrics::TILE_RADIUS);
                let painter = cols[idx].painter();
                painter.rect_filled(rect, radius, fill);
                let stroke = if selected {
                    Stroke::new(1.5, palette.accent)
                } else {
                    Stroke::new(1.0, palette.border)
                };
                painter.rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
                paint_focus_ring(&cols[idx], palette, rect, &resp, ColimaMetrics::TILE_RADIUS);
                resp.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, format!("{title} preset: {sub}"))
                });
                painter.text(
                    egui::Pos2::new(rect.left() + 12.0, rect.center().y - 9.0),
                    egui::Align2::LEFT_CENTER,
                    title,
                    egui::FontId::new(14.0, Weight::SemiBold.family()),
                    if selected {
                        palette.accent_text
                    } else {
                        palette.text_primary
                    },
                );
                painter.text(
                    egui::Pos2::new(rect.left() + 12.0, rect.center().y + 10.0),
                    egui::Align2::LEFT_CENTER,
                    sub,
                    egui::FontId::monospace(12.0),
                    palette.text_secondary,
                );
                if resp.hovered() {
                    cols[idx].ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    state.config.cpu = *cpu;
                    state.config.memory_gb = *mem;
                    state.config.disk_gb = *disk;
                    state.config.kubernetes = *k8s;
                }
            }
        });

        sheet_section(ui, palette, "Profile Identity", |_| {});
        Grid::new("new_profile_identity_grid")
            .num_columns(2)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                let label = ui.label("Name *");
                let resp = styled_text_input(
                    ui,
                    palette,
                    &mut state.config.name,
                    "e.g. dev",
                    220.0,
                    true,
                )
                .labelled_by(label.id);
                focus_on_open(ui, &resp);
                if resp.changed() && !state.config.name.is_empty() {
                    state.has_edited_name = true;
                }
                enter_submitted = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.end_row();

                ui.allocate_space(Vec2::ZERO);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Lowercase letters, digits and -, starting with a letter or digit")
                            .size(13.0)
                            .color(palette.text_secondary),
                    );
                    field_errors(ui, palette, &visible_errors, ProfileField::Name);
                });
                ui.end_row();

                let label = ui.label("VM driver");
                ui.scope(|ui| {
                    segmented_control(ui, palette, &VMType::ALL, &mut state.config.vm_type, |v| {
                        v.display_name()
                    })
                })
                .response
                .labelled_by(label.id);
                ui.end_row();

                let label = ui.label("Runtime");
                ui.scope(|ui| {
                    segmented_control(ui, palette, &ContainerRuntime::ALL, &mut state.config.runtime, |r| {
                        r.as_str()
                    })
                })
                .response
                .labelled_by(label.id);
                ui.end_row();

                let label = ui.label("Architecture");
                ui.scope(|ui| {
                    segmented_control(ui, palette, &VMArchitecture::ALL, &mut state.config.arch, |a| {
                        a.as_str()
                    })
                })
                .response
                .labelled_by(label.id);
                ui.end_row();
            });

        sheet_section(ui, palette, "Compute Allocation", |ui| {
            meta_chip(
                ui,
                palette,
                &format!("Host: {} CPUs · {} GB RAM", host.cpu_count, host.memory_gb),
                true,
                None,
            );
        });
        Grid::new("new_profile_compute_grid")
            .num_columns(2)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                let label = ui.label("CPU cores");
                let mut cpu_u32 = state.config.cpu as u32;
                stepper_u32(
                    ui,
                    palette,
                    &mut cpu_u32,
                    1..=(host.max_cpu() as u32),
                    1,
                    " vCPU",
                    "CPU cores",
                    label.id,
                );
                state.config.cpu = cpu_u32 as usize;
                ui.end_row();
                error_row(ui, palette, &visible_errors, ProfileField::Cpu);

                let label = ui.label("Memory");
                let mut mem_u32 = state.config.memory_gb as u32;
                stepper_u32(
                    ui,
                    palette,
                    &mut mem_u32,
                    1..=(host.max_memory_gb() as u32),
                    1,
                    " GB",
                    "Memory",
                    label.id,
                );
                state.config.memory_gb = mem_u32 as usize;
                ui.end_row();
                error_row(ui, palette, &visible_errors, ProfileField::Memory);

                let label = ui.label("Disk");
                let mut disk_u32 = state.config.disk_gb as u32;
                stepper_u32(
                    ui,
                    palette,
                    &mut disk_u32,
                    (ProfileCreateConfig::MINIMUM_DISK_GB as u32)..=2048,
                    5,
                    " GB",
                    "Disk",
                    label.id,
                );
                state.config.disk_gb = disk_u32 as usize;
                ui.end_row();
                error_row(ui, palette, &visible_errors, ProfileField::Disk);
            });

        sheet_section(ui, palette, "Features", |_| {});
        styled_checkbox(
            ui,
            palette,
            &mut state.config.kubernetes,
            "Enable Kubernetes (--kubernetes)",
            "Enable Kubernetes (--kubernetes)",
            true,
        );
        styled_checkbox(
            ui,
            palette,
            &mut state.config.rosetta,
            "Enable Rosetta x86_64 emulation (--vz-rosetta)",
            "Enable Rosetta x86_64 emulation (--vz-rosetta)",
            true,
        );
        field_errors(ui, palette, &visible_errors, ProfileField::Rosetta);
        styled_checkbox(
            ui,
            palette,
            &mut state.config.network_address,
            "Assign reachable IP address (--network-address)",
            "Assign reachable IP address (--network-address)",
            true,
        );
    });

    command_preview(ui, palette, &state.config.command_preview("colima"));

    sheet_footer(ui, |ui| {
        // Enabled while invalid, so a click can reveal why (an untouched name shows no error yet).
        if primary_button_enabled(ui, palette, "Create & Start", !is_in_flight).clicked()
            || (enter_submitted && !is_in_flight)
        {
            state.attempted_submit = true;
            if all_errors.is_empty() {
                let pending = state.config.clone();
                // Synchronously, so the next frame already shows the new profile selected.
                profile_store.begin_create(&pending);
                let store = Arc::clone(profile_store);
                rt.spawn(async move {
                    store.create_and_start(pending).await;
                });
                should_close = true;
            }
        }
        if secondary_button(ui, palette, "Cancel").clicked() {
            should_close = true;
        }
    });

    should_close
}

pub fn render_run_container_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut RunContainerSheetState,
    image_store: &Arc<ImageStore>,
    container_store: &Arc<ContainerStore>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;
    if state.is_submitting
        && let Some(succeeded) = submission_result(ui.ctx())
    {
        state.is_submitting = false;
        // A failure keeps the sheet open on the user's input, with the store's error shown.
        should_close = succeeded;
    }
    let errors = state.config.validate();
    let can_run = errors.is_empty() && !state.is_submitting;

    let image_error = image_store.state().last_error.clone();

    let mut enter_submitted = false;
    ScrollArea::vertical().max_height(sheet_scroll_height(ui)).show(ui, |ui| {
        if let Some(err) = image_error
            && notice_banner(ui, palette, NoticeKind::Error, &err, true)
        {
            image_store.dismiss_error();
        }

        section_header(ui, palette, "Container", |_| {});
        ui.add_space(10.0);
        Grid::new("run_container_basic_grid")
            .num_columns(2)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                let label = ui.label("Image *");
                let image = styled_text_input(
                    ui,
                    palette,
                    &mut state.config.image,
                    "nginx:latest",
                    340.0,
                    true,
                )
                .labelled_by(label.id);
                ui.end_row();

                let label = ui.label("Name (optional)");
                let name = styled_text_input(
                    ui,
                    palette,
                    &mut state.config.name,
                    "my-container",
                    340.0,
                    true,
                )
                .labelled_by(label.id);
                ui.end_row();

                enter_submitted = (image.lost_focus() || name.lost_focus())
                    && ui.input(|i| i.key_pressed(Key::Enter));
            });

        sheet_section(ui, palette, "Port Mappings", |ui| {
            if secondary_button(ui, palette, "+ Add port").clicked() {
                state.config.port_mappings.push(PortMappingEntry::default());
            }
        });
        let mut remove_idx = None;
        for (idx, mapping) in state.config.port_mappings.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                styled_text_input(
                    ui,
                    palette,
                    &mut mapping.host_port,
                    "Host (8080)",
                    120.0,
                    true,
                );
                ui.label(":");
                styled_text_input(
                    ui,
                    palette,
                    &mut mapping.container_port,
                    "Container (80)",
                    120.0,
                    true,
                );
                if destructive_icon_button(
                    ui,
                    palette,
                    UiIcon::Trash,
                    &format!("Remove port {}", idx + 1),
                    true,
                )
                .clicked()
                {
                    remove_idx = Some(idx);
                }
            });
        }
        if let Some(idx) = remove_idx {
            state.config.port_mappings.remove(idx);
        }

        sheet_section(ui, palette, "Environment Variables", |ui| {
            if secondary_button(ui, palette, "+ Add variable").clicked() {
                state.config.env_vars.push(EnvVarEntry::default());
            }
        });
        let mut remove_idx = None;
        for (idx, env) in state.config.env_vars.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                styled_text_input(ui, palette, &mut env.key, "KEY", 150.0, true);
                ui.label("=");
                styled_text_input(ui, palette, &mut env.value, "value", 190.0, true);
                if destructive_icon_button(
                    ui,
                    palette,
                    UiIcon::Trash,
                    &format!("Remove variable {}", idx + 1),
                    true,
                )
                .clicked()
                {
                    remove_idx = Some(idx);
                }
            });
        }
        if let Some(idx) = remove_idx {
            state.config.env_vars.remove(idx);
        }

        sheet_section(ui, palette, "Volume Mounts", |ui| {
            if secondary_button(ui, palette, "+ Add mount").clicked() {
                state.config.volume_mounts.push(VolumeMountEntry::default());
            }
        });
        let mut remove_idx = None;
        for (idx, mount) in state.config.volume_mounts.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                styled_text_input(
                    ui,
                    palette,
                    &mut mount.host_path,
                    "Host folder path",
                    250.0,
                    true,
                );
                if secondary_button(ui, palette, "Choose…").clicked()
                    && let Some(folder) = rfd::FileDialog::new().pick_folder()
                {
                    mount.host_path = folder.to_string_lossy().into_owned();
                }
                if destructive_icon_button(
                    ui,
                    palette,
                    UiIcon::Trash,
                    &format!("Remove mount {}", idx + 1),
                    true,
                )
                .clicked()
                {
                    remove_idx = Some(idx);
                }
            });
            ui.horizontal(|ui| {
                styled_text_input(
                    ui,
                    palette,
                    &mut mount.container_path,
                    "Container path (e.g. /usr/share/nginx/html)",
                    290.0,
                    true,
                );
                styled_checkbox(ui, palette, &mut mount.read_only, "Read-only", "Read-only", true);
            });
            ui.add_space(4.0);
        }
        if let Some(idx) = remove_idx {
            state.config.volume_mounts.remove(idx);
        }

        sheet_section(ui, palette, "Execution Options", |_| {});
        ui.horizontal(|ui| {
            let label = ui.label("Restart policy:");
            ComboBox::from_id_salt("run_container_restart_policy")
                .selected_text(state.config.restart_policy.as_str())
                .width(150.0)
                .height(34.0)
                .icon({
                    let color = palette.text_secondary;
                    move |ui, rect, _, _| paint_icon(ui.painter(), rect.expand(3.0), UiIcon::ChevronDown, color)
                })
                .show_ui(ui, |ui| {
                    for policy in RestartPolicy::ALL {
                        ui.selectable_value(
                            &mut state.config.restart_policy,
                            policy,
                            policy.as_str(),
                        );
                    }
                })
                .response
                .labelled_by(label.id);
        });
        ui.add_space(6.0);
        styled_checkbox(
            ui,
            palette,
            &mut state.config.detached,
            "Run detached (-d)",
            "Run detached (-d)",
            true,
        );
        styled_checkbox(
            ui,
            palette,
            &mut state.config.auto_remove,
            "Auto-remove when container exits (--rm)",
            "Auto-remove when container exits (--rm)",
            true,
        );

        if !errors.is_empty() {
            ui.add_space(12.0);
            notice_banner(ui, palette, NoticeKind::Error, &errors.join("\n"), false);
        }
    });

    command_preview(
        ui,
        palette,
        &state.config.command_preview(state.context_name.as_deref()),
    );

    sheet_footer(ui, |ui| {
        if primary_button_enabled(ui, palette, "Run", can_run).clicked() || (enter_submitted && can_run) {
            state.is_submitting = true;
            image_store.dismiss_error();
            let slot = start_submission(ui.ctx());
            let ctx = ui.ctx().clone();
            let config = state.config.clone();
            let img_store = Arc::clone(image_store);
            let ctr_store = Arc::clone(container_store);
            rt.spawn(async move {
                let succeeded = img_store.run_container(&config).await;
                finish_submission(&slot, &ctx, succeeded);
                if succeeded {
                    ctr_store.refresh(false).await;
                    let active = ctr_store.state().active_container_images();
                    img_store.sync_in_use(active);
                }
            });
        }
        if secondary_button(ui, palette, "Cancel").clicked() {
            should_close = true;
        }
        if state.is_submitting {
            ui.spinner();
        }
    });

    should_close
}

pub fn render_tag_image_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut TagImageSheetState,
    image_store: &Arc<ImageStore>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;
    if state.is_submitting
        && let Some(succeeded) = submission_result(ui.ctx())
    {
        state.is_submitting = false;
        // A failure keeps the sheet open on the user's input, with the store's error shown.
        should_close = succeeded;
    }
    let source_ref = if state.image.is_dangling() {
        state.image.id.clone()
    } else {
        state.image.display_reference()
    };
    let trimmed = state.target_reference.trim().to_string();
    let valid = crate::models::image::ImageTagValidator::is_valid(&trimmed);
    let in_flight = image_store.state().is_in_flight(&source_ref);
    let can_tag = valid && !state.is_submitting && !in_flight;

    let mut enter_submitted = false;
    inset_group(ui, palette, |ui| {
        ui.label(caption_text("SOURCE", palette.text_secondary));
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(format!(
                    "{} ({})",
                    state.image.display_reference(),
                    state.image.short_id()
                ))
                .size(14.0)
                .family(mono_semibold_family()),
            )
            .wrap(),
        );
    });

    ui.add_space(18.0);
    let target_label = ui.label(caption_text("TARGET (REPO[:TAG]) *", palette.text_secondary));
    ui.add_space(6.0);
    let resp = styled_text_input(
        ui,
        palette,
        &mut state.target_reference,
        "myrepo/app:v1.0",
        f32::INFINITY,
        true,
    )
    .labelled_by(target_label.id);
    focus_on_open(ui, &resp);
    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && can_tag {
        enter_submitted = true;
    }

    if !trimmed.is_empty() && !valid {
        ui.add_space(12.0);
        notice_banner(
            ui,
            palette,
            NoticeKind::Error,
            "Enter a valid reference in repo[:tag] format using lowercase repository characters.",
            false,
        );
    }
    let image_error = image_store.state().last_error.clone();
    if let Some(err) = image_error {
        ui.add_space(12.0);
        if notice_banner(ui, palette, NoticeKind::Error, &err, true) {
            image_store.dismiss_error();
        }
    }

    sheet_footer(ui, |ui| {
        if primary_button_enabled(ui, palette, "Tag", can_tag).clicked() || enter_submitted {
            state.is_submitting = true;
            image_store.dismiss_error();
            let slot = start_submission(ui.ctx());
            let ctx = ui.ctx().clone();
            let store = Arc::clone(image_store);
            let src = source_ref.clone();
            let tgt = trimmed.clone();
            rt.spawn(async move {
                let succeeded = store.tag(&src, &tgt).await;
                finish_submission(&slot, &ctx, succeeded);
            });
        }
        if secondary_button(ui, palette, "Cancel").clicked() {
            should_close = true;
        }
        if state.is_submitting {
            ui.spinner();
        }
    });

    should_close
}

pub fn render_image_inspect_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    state: &mut ImageInspectSheetState,
    image_store: &Arc<ImageStore>,
) -> bool {
    let mut should_close = false;
    let (inspect_info, history) = {
        let st = image_store.state();
        let inspect = if st.inspected_image_id.as_deref() == Some(state.image.id.as_str()) {
            st.inspect_info.clone()
        } else {
            None
        };
        (inspect, st.history_layers.clone())
    };

    ui.add(
        egui::Label::new(
            RichText::new(state.image.display_reference())
                .size(16.0)
                .family(Weight::SemiBold.family()),
        )
        .truncate(),
    )
    .on_hover_text(state.image.display_reference());
    ui.label(
        RichText::new(format!("ID: {} · {}", state.image.short_id(), state.image.size))
            .monospace()
            .size(13.0)
            .color(palette.text_secondary),
    );

    let footer_h = 22.0 + crate::ui::components::BUTTON_HEIGHT;
    ScrollArea::vertical()
        .max_height((ui.available_height() - footer_h).max(160.0))
        .show(ui, |ui| {
        sheet_section(ui, palette, "Inspect Metadata", |_| {});
        if let Some(info) = inspect_info {
            inset_group(ui, palette, |ui| {
                let or_dash = |v: String| if v.is_empty() { "—".to_string() } else { v };
                metadata_row(ui, palette, "OS / ARCH", &format!("{} / {}", info.os, info.architecture));
                metadata_row(ui, palette, "CREATED", &or_dash(info.created.clone()));
                metadata_row(ui, palette, "ENTRYPOINT", &or_dash(info.entrypoint.join(" ")));
                metadata_row(ui, palette, "CMD", &or_dash(info.cmd.join(" ")));
                metadata_row(ui, palette, "EXPOSED PORTS", &or_dash(info.exposed_ports.join(", ")));
            });

            if !info.env.is_empty() {
                sheet_section(ui, palette, "Environment", |_| {});
                inset_group(ui, palette, |ui| {
                    for (idx, entry) in info.env.iter().enumerate() {
                        let (k, v) = entry.split_once('=').unwrap_or((entry.as_str(), ""));
                        let env_var = ContainerEnvVar::new(k, v);
                        let is_secret = env_var.is_secret();
                        let revealed = !is_secret || state.revealed_env_indices.contains(&idx);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&env_var.key)
                                        .size(13.0)
                                        .family(mono_semibold_family())
                                        .color(palette.text_primary),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&env_var.key);
                            if is_secret {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary_button(
                                        ui,
                                        palette,
                                        if revealed { "Hide" } else { "Reveal" },
                                    )
                                    .clicked()
                                    {
                                        if state.revealed_env_indices.contains(&idx) {
                                            state.revealed_env_indices.remove(&idx);
                                        } else {
                                            state.revealed_env_indices.insert(idx);
                                        }
                                    }
                                });
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(if revealed {
                                    &env_var.value
                                } else {
                                    "••••••••"
                                })
                                .monospace()
                                .size(13.0)
                                .color(palette.text_secondary),
                            )
                            .wrap(),
                        );
                        if idx + 1 < info.env.len() {
                            ui.add_space(10.0);
                        }
                    }
                });
            }
        } else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Loading inspect metadata…");
            });
        }

        sheet_section(ui, palette, &format!("Layer History ({})", history.len()), |_| {});
        if history.is_empty() {
            inset_group(ui, palette, |ui| {
                ui.label(RichText::new("No layer history available.").color(palette.text_secondary));
            });
        } else {
            for layer in history {
                inset_group(ui, palette, |ui| {
                    ui.horizontal(|ui| {
                        let id_label = if layer.id.is_empty() {
                            "<missing>"
                        } else {
                            &layer.id
                        };
                        ui.label(RichText::new(id_label).size(13.0).family(mono_semibold_family()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(&layer.created_since)
                                    .size(13.0)
                                    .color(palette.text_secondary),
                            );
                            meta_chip(ui, palette, &layer.size, true, None);
                        });
                    });
                    if !layer.created_by.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&layer.created_by)
                                    .monospace()
                                    .size(12.0)
                                    .color(palette.text_secondary),
                            )
                            .wrap(),
                        );
                    }
                });
                ui.add_space(8.0);
            }
        }
    });

    sheet_footer(ui, |ui| {
        if primary_button(ui, palette, "Done").clicked() {
            should_close = true;
        }
    });

    should_close
}

fn metadata_row(ui: &mut Ui, palette: &ColimaPalette, label: &str, value: &str) {
    ui.horizontal_top(|ui| {
        ui.add_sized([120.0, 18.0], egui::Label::new(caption_text(label, palette.text_secondary)));
        ui.add(egui::Label::new(RichText::new(value).monospace().size(13.0).color(palette.text_primary)).wrap());
    });
}

pub fn render_confirm_destructive_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    conf: &mut DestructiveConfirmation,
) -> (bool, bool) {
    let mut should_close = false;
    let mut confirmed = false;

    ui.add(
        egui::Label::new(
            RichText::new(&conf.message)
                .size(14.0)
                .color(palette.text_secondary),
        )
        .wrap(),
    );

    let mut enter_submitted = false;
    if let Some(required) = conf.required_text.clone() {
        ui.add_space(18.0);
        let label = ui.label(caption_text(&format!("TYPE '{required}' TO CONFIRM"), palette.text_secondary));
        ui.add_space(6.0);
        let resp = styled_text_input(
            ui,
            palette,
            &mut conf.typed_text,
            &required,
            f32::INFINITY,
            true,
        )
        .labelled_by(label.id);
        focus_on_open(ui, &resp);
        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && conf.can_confirm() {
            enter_submitted = true;
        }
    }

    let can_confirm = conf.can_confirm();
    sheet_footer(ui, |ui| {
        if destructive_button_enabled(ui, palette, &conf.confirm_label, true, can_confirm)
            .clicked()
            || enter_submitted
        {
            confirmed = true;
            should_close = true;
        }
        if secondary_button(ui, palette, "Cancel").clicked() {
            should_close = true;
        }
    });

    (should_close, confirmed)
}

pub fn render_settings_sheet(
    ui: &mut Ui,
    palette: &ColimaPalette,
    profile_store: &Arc<ProfileStore>,
    settings: &Arc<Mutex<AppSettings>>,
    rt: &tokio::runtime::Handle,
) -> bool {
    let mut should_close = false;

    // Scrolls so the Done footer stays on screen in short windows.
    ScrollArea::vertical().max_height(sheet_scroll_height(ui)).show(ui, |ui| {
    inset_group(ui, palette, |ui| {
        ui.horizontal(|ui| {
            brand_mark(ui, palette, 38.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Colima UI").size(16.0).family(Weight::SemiBold.family()));
                    meta_chip(
                        ui,
                        palette,
                        concat!("v", env!("CARGO_PKG_VERSION")),
                        true,
                        Some(palette.accent),
                    );
                });
                ui.label(
                    RichText::new("Native macOS container & VM manager (Rust)")
                        .size(13.0)
                        .color(palette.text_secondary),
                );
            });
        });
    });

    let (mut mode, mut launch_at_login, launch_err, mut colima_ovr, mut docker_ovr) = {
        let guard = settings.lock().expect("settings lock");
        (
            guard.data.appearance_mode,
            guard.launch_at_login,
            guard.launch_at_login_error.clone(),
            guard.data.colima_path_override.clone(),
            guard.data.docker_path_override.clone(),
        )
    };

    sheet_section(ui, palette, "Appearance", |_| {});
    if segmented_control(ui, palette, &AppearanceMode::ALL, &mut mode, |m| m.label()) {
        settings
            .lock()
            .expect("settings lock")
            .set_appearance_mode(mode);
    }

    sheet_section(ui, palette, "Startup", |_| {});
    if styled_checkbox(
        ui,
        palette,
        &mut launch_at_login,
        "Launch Colima UI at login",
        "Launch Colima UI at login",
        true,
    )
    .changed()
    {
        settings
            .lock()
            .expect("settings lock")
            .set_launch_at_login(launch_at_login);
    }
    if let Some(err) = launch_err
        && notice_banner(ui, palette, NoticeKind::Error, &err, false)
    {
        settings
            .lock()
            .expect("settings lock")
            .dismiss_launch_at_login_error();
    }

    sheet_section(ui, palette, "CLI Binaries", |ui| {
        if secondary_button(ui, palette, "Re-check Binaries").clicked() {
            let store = Arc::clone(profile_store);
            rt.spawn(async move {
                store.refresh(false).await;
            });
        }
    });
    let label = ui.label(caption_text("COLIMA PATH OVERRIDE", palette.text_secondary));
    if styled_text_input(
        ui,
        palette,
        &mut colima_ovr,
        "/opt/homebrew/bin/colima",
        f32::INFINITY,
        true,
    )
    .labelled_by(label.id)
    .changed()
    {
        settings
            .lock()
            .expect("settings lock")
            .set_colima_path_override(colima_ovr);
    }
    ui.add_space(10.0);
    let label = ui.label(caption_text("DOCKER PATH OVERRIDE", palette.text_secondary));
    if styled_text_input(
        ui,
        palette,
        &mut docker_ovr,
        "/opt/homebrew/bin/docker",
        f32::INFINITY,
        true,
    )
    .labelled_by(label.id)
    .changed()
    {
        settings
            .lock()
            .expect("settings lock")
            .set_docker_path_override(docker_ovr);
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new("Leave blank to resolve from Homebrew paths.")
            .size(13.0)
            .color(palette.text_secondary),
    );
    });

    sheet_footer(ui, |ui| {
        if primary_button(ui, palette, "Done").clicked() {
            should_close = true;
        }
    });

    should_close
}
