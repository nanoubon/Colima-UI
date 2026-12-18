use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, ViewportBuilder, ViewportCommand, ViewportId};

use crate::core::binary_locator::{BinaryLocating, BinaryLocator};
use crate::core::settings::AppSettings;
use crate::core::theme::apply_theme;
use crate::models::profile_create::HostCapabilities;
use crate::stores::container_store::ContainerStore;
use crate::stores::image_store::ImageStore;
use crate::stores::profile_store::{ProfileStore, ProfileTab, RepaintCallback, SidebarSelection};
use crate::ui::main_window::{render_main_window, MainWindowUiState};
use crate::ui::menubar_popover::{render_menubar_popover, PopoverIntent};
use crate::ui::onboarding::OnboardingUiState;
use crate::ui::sheets::{render_active_modal, ActiveModal, NewProfileSheetState};
use crate::ui::tray::{TrayAction, TrayController};

/// How long after focus loss closed the popover a tray click still counts as the click that closed it.
const POPOVER_BLUR_GRACE: Duration = Duration::from_millis(500);

pub struct ColimaUiApp {
    pub profile_store: Arc<ProfileStore>,
    pub container_store: Arc<ContainerStore>,
    pub image_store: Arc<ImageStore>,
    pub settings: Arc<Mutex<AppSettings>>,
    pub rt: tokio::runtime::Runtime,
    pub host: HostCapabilities,

    pub main_ui_state: MainWindowUiState,
    pub popover_onboarding_state: OnboardingUiState,
    pub active_modal: Option<ActiveModal>,
    pub show_popover: bool,
    pub confirm_quit: bool,
    /// Restore a form and its input if the user cancels the quit prompt.
    modal_before_quit: Option<ActiveModal>,

    /// The popover held focus since it opened, so losing focus now means the user clicked away.
    popover_had_focus: bool,
    popover_needs_focus: bool,
    popover_blurred_at: Option<Instant>,
    enable_tray: bool,
    tray: Option<TrayController>,
    tray_init_attempted: bool,
    initial_refresh_triggered: bool,
    window_fitted: bool,
}

impl ColimaUiApp {
    pub fn live(ctx: &egui::Context) -> Self {
        ctx.set_fonts(crate::core::theme::font_definitions());
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        let ctx_repaint = ctx.clone();
        let repaint: RepaintCallback = Arc::new(move || {
            ctx_repaint.request_repaint();
        });

        let settings = Arc::new(Mutex::new(AppSettings::live()));
        let locator: Arc<dyn BinaryLocating> = Arc::new(BinaryLocator::live(Arc::clone(&settings)));
        let profile_store = ProfileStore::live(locator, Some(Arc::clone(&repaint)));
        let container_store = ContainerStore::new(Duration::from_secs(3), Some(Arc::clone(&repaint)));
        let image_store = ImageStore::new(Duration::from_secs(3), Some(repaint));

        Self {
            profile_store,
            container_store,
            image_store,
            settings,
            rt,
            host: HostCapabilities::current(),
            main_ui_state: MainWindowUiState::default(),
            popover_onboarding_state: OnboardingUiState::default(),
            active_modal: None,
            show_popover: false,
            popover_had_focus: false,
            popover_needs_focus: false,
            popover_blurred_at: None,
            confirm_quit: false,
            modal_before_quit: None,
            enable_tray: true,
            tray: None,
            tray_init_attempted: false,
            initial_refresh_triggered: false,
            window_fitted: false,
        }
    }

    pub fn with_stores(
        profile_store: Arc<ProfileStore>,
        container_store: Arc<ContainerStore>,
        image_store: Arc<ImageStore>,
        settings: Arc<Mutex<AppSettings>>,
        enable_tray: bool,
    ) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        Self {
            profile_store,
            container_store,
            image_store,
            settings,
            rt,
            host: HostCapabilities::current(),
            main_ui_state: MainWindowUiState::default(),
            popover_onboarding_state: OnboardingUiState::default(),
            active_modal: None,
            show_popover: false,
            popover_had_focus: false,
            popover_needs_focus: false,
            popover_blurred_at: None,
            confirm_quit: false,
            modal_before_quit: None,
            enable_tray,
            tray: None,
            tray_init_attempted: !enable_tray,
            initial_refresh_triggered: true,
            window_fitted: true,
        }
    }

    pub fn has_active_actions(&self) -> bool {
        self.profile_store.state().has_active_actions()
            || self.container_store.state().has_active_actions()
            || self.image_store.state().has_active_actions()
    }

    fn trigger_refresh_all(&self) {
        let p = Arc::clone(&self.profile_store);
        let c = Arc::clone(&self.container_store);
        let i = Arc::clone(&self.image_store);
        self.rt.spawn(async move {
            p.refresh(false).await;
            let has_c = c.state().active_profile_name.is_some();
            if has_c {
                c.refresh(false).await;
            }
            let has_i = i.state().active_profile_name.is_some();
            if has_i {
                let active = c.state().active_container_images();
                i.refresh(active, false).await;
            }
        });
    }

    fn open_new_profile(&mut self, ctx: &egui::Context) {
        self.open_sheet(ctx, || ActiveModal::NewProfile(NewProfileSheetState::default()));
    }

    /// Shows the main window with `sheet` on it, unless a sheet is already open: replacing it would discard its input.
    fn open_sheet(&mut self, ctx: &egui::Context, sheet: impl FnOnce() -> ActiveModal) {
        self.show_main_window(ctx);
        if self.active_modal.is_none() {
            self.active_modal = Some(sheet());
        }
    }

    fn hide_popover(&mut self) {
        self.show_popover = false;
        self.popover_had_focus = false;
        self.profile_store
            .set_menu_bar_visible(false, self.rt.handle());
    }

    fn open_logs(&mut self, ctx: &egui::Context) {
        {
            let mut st = self.profile_store.state();
            if let Some(target) = st
                .sidebar_selection
                .as_ref()
                .map(|s| s.profile_name().to_string())
                .or_else(|| st.profiles.first().map(|p| p.name.clone()))
            {
                st.sidebar_selection = Some(SidebarSelection::Overview(target));
            }
            st.selected_profile_tab = ProfileTab::Logs;
        }
        self.show_main_window(ctx);
    }

    fn show_main_window(&mut self, ctx: &egui::Context) {
        // These commands can originate inside the menu bar's child viewport.
        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(true));
        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        self.profile_store
            .set_main_window_visible(true, self.rt.handle());
    }

    fn allow_quit(&mut self, ctx: &egui::Context) -> bool {
        if self.confirm_quit {
            return true;
        }
        if self.show_popover {
            self.hide_popover();
        }
        if self.has_active_actions() {
            if !matches!(self.active_modal, Some(ActiveModal::QuitGuard)) {
                self.modal_before_quit = self.active_modal.replace(ActiveModal::QuitGuard);
            }
            self.show_main_window(ctx);
            return false;
        }
        self.confirm_quit = true;
        true
    }

    fn request_quit(&mut self, ctx: &egui::Context) {
        if self.allow_quit(ctx) {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
        }
    }

    fn handle_tray_actions(&mut self, ctx: &egui::Context) {
        let profiles = self.profile_store.state().profiles.clone();
        if let Some(tray) = &mut self.tray {
            tray.sync_profiles(&profiles);
            let actions = tray.poll_actions();
            for action in actions {
                match action {
                    TrayAction::TogglePopover => {
                        // Pressing the tray icon takes focus from the open popover, which closes it;
                        // the release that follows must not reopen it.
                        let closed_by_this_click = self
                            .popover_blurred_at
                            .take()
                            .is_some_and(|at| at.elapsed() < POPOVER_BLUR_GRACE);
                        if self.show_popover {
                            self.hide_popover();
                        } else if !closed_by_this_click {
                            self.show_popover = true;
                            self.popover_needs_focus = true;
                            self.profile_store
                                .set_menu_bar_visible(true, self.rt.handle());
                        }
                    }
                    TrayAction::OpenMainWindow => {
                        self.show_main_window(ctx);
                    }
                    TrayAction::NewProfile => {
                        self.open_new_profile(ctx);
                    }
                    TrayAction::OpenSettings => {
                        self.open_sheet(ctx, || ActiveModal::Settings);
                    }
                    TrayAction::Quit => {
                        self.request_quit(ctx);
                        return;
                    }
                    TrayAction::StartProfile(name) => {
                        let store = Arc::clone(&self.profile_store);
                        self.rt.spawn(async move { store.start(&name).await });
                    }
                    TrayAction::StopProfile(name) => {
                        let store = Arc::clone(&self.profile_store);
                        self.rt.spawn(async move { store.stop(&name).await });
                    }
                    TrayAction::RestartProfile(name) => {
                        let store = Arc::clone(&self.profile_store);
                        self.rt.spawn(async move { store.restart(&name).await });
                    }
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (cmd_n, cmd_r, cmd_l, cmd_comma) = ctx.input(|i| {
            let cmd = Modifiers::COMMAND;
            (
                i.key_pressed(Key::N) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::R) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::L) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::Comma) && i.modifiers.matches_logically(cmd),
            )
        });

        if cmd_n {
            self.open_new_profile(ctx);
        }
        if cmd_r {
            self.trigger_refresh_all();
        }
        if cmd_l {
            self.open_logs(ctx);
        }
        if cmd_comma {
            self.open_sheet(ctx, || ActiveModal::Settings);
        }
    }

    pub fn render_root_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mode = self.settings.lock().expect("settings lock").data.appearance_mode;
        let palette = apply_theme(&ctx, mode);

        let rt_handle = self.rt.handle().clone();
        render_main_window(
            ui,
            &palette,
            &self.profile_store,
            &self.container_store,
            &self.image_store,
            &self.settings,
            &mut self.main_ui_state,
            &mut self.active_modal,
            self.host,
            &rt_handle,
        );

        render_active_modal(
            &ctx,
            &palette,
            &mut self.active_modal,
            &self.profile_store,
            &self.container_store,
            &self.image_store,
            &self.settings,
            self.host,
            &rt_handle,
            &mut self.confirm_quit,
        );
        if self.active_modal.is_none() && !self.confirm_quit {
            self.active_modal = self.modal_before_quit.take();
        }
    }

    pub fn render_popover_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Q)) {
            self.request_quit(&ctx);
            return;
        }
        let mode = self.settings.lock().expect("settings lock").data.appearance_mode;
        let palette = apply_theme(&ctx, mode);
        let rt_handle = self.rt.handle().clone();

        let intent = render_menubar_popover(
            ui,
            &palette,
            &self.profile_store,
            &self.settings,
            &mut self.popover_onboarding_state,
            self.host,
            &rt_handle,
        );

        match intent {
            PopoverIntent::None => {}
            PopoverIntent::OpenMainWindow => {
                self.hide_popover();
                self.show_main_window(&ctx);
            }
            PopoverIntent::OpenNewProfile => {
                self.hide_popover();
                self.open_new_profile(&ctx);
            }
            PopoverIntent::OpenContainers(_) => {
                self.hide_popover();
                self.show_main_window(&ctx);
            }
            PopoverIntent::Quit => self.request_quit(&ctx),
        }
    }
}

impl eframe::App for ColimaUiApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // A native close already exits eframe. Only veto it while asking for confirmation.
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.allow_quit(ctx) {
                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::CancelClose);
            }
            return;
        }
        if self.confirm_quit {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Q)) {
            self.request_quit(ctx);
            return;
        }

        if self.enable_tray && !self.tray_init_attempted {
            self.tray_init_attempted = true;
            match TrayController::initialize(ctx, self.rt.handle()) {
                Ok(controller) => self.tray = Some(controller),
                Err(err) => tracing::warn!("Tray icon unavailable: {err}"),
            }
        }

        // Fit the window to the screen once the monitor size is known (often not on frame 1).
        if !self.window_fitted
            && let Some(monitor) = ctx.input(|i| i.viewport().monitor_size)
        {
            self.window_fitted = true;
            let size = egui::vec2(
                (monitor.x - 160.0).clamp(1080.0, 1440.0),
                (monitor.y - 120.0).clamp(680.0, 960.0),
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }

        if !self.initial_refresh_triggered {
            self.initial_refresh_triggered = true;
            self.profile_store
                .set_main_window_visible(true, self.rt.handle());
            let store = Arc::clone(&self.profile_store);
            self.rt.spawn(async move {
                store.refresh(false).await;
            });
        }

        self.handle_tray_actions(ctx);
        self.handle_shortcuts(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.confirm_quit {
            return;
        }
        self.render_root_ui(ui);

        if self.show_popover {
            let ctx = ui.ctx().clone();
            let popover_id = ViewportId::from_hash_of("colima_menubar_popover");
            let builder = ViewportBuilder::default()
                .with_title("Colima")
                .with_inner_size([360.0, 600.0])
                .with_min_inner_size([360.0, 600.0])
                .with_always_on_top();

            ctx.show_viewport_immediate(popover_id, builder, |ui, _class| {
                if std::mem::take(&mut self.popover_needs_focus) {
                    // A tray click leaves the app inactive; without focus, Escape and focus loss never reach the popover.
                    ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
                }
                let (close_requested, escape, focused) = ui.ctx().input(|i| {
                    (i.viewport().close_requested(), i.key_pressed(Key::Escape), i.viewport().focused)
                });
                // Escape closes the docker-context ComboBox first.
                let escape = escape && !egui::Popup::is_any_open(ui.ctx());
                if focused == Some(true) {
                    self.popover_had_focus = true;
                }
                // A new window reports unfocused before it gains focus, so only a loss after focus counts.
                let lost_focus = self.popover_had_focus && focused == Some(false);
                if close_requested || escape || lost_focus {
                    if close_requested {
                        ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    }
                    if lost_focus {
                        self.popover_blurred_at = Some(Instant::now());
                    }
                    self.hide_popover();
                    return;
                }
                self.render_popover_ui(ui);
            });
        }
    }
}
