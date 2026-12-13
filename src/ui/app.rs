use std::sync::{Arc, Mutex};
use std::time::Duration;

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
    pub main_window_visible: bool,
    pub confirm_quit: bool,

    enable_tray: bool,
    tray: Option<TrayController>,
    tray_init_attempted: bool,
    initial_refresh_triggered: bool,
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
            main_window_visible: true,
            confirm_quit: false,
            enable_tray: true,
            tray: None,
            tray_init_attempted: false,
            initial_refresh_triggered: false,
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
            main_window_visible: true,
            confirm_quit: false,
            enable_tray,
            tray: None,
            tray_init_attempted: !enable_tray,
            initial_refresh_triggered: true,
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
        self.show_main_window(ctx);
        self.active_modal = Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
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
        self.main_window_visible = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        self.profile_store
            .set_main_window_visible(true, self.rt.handle());
    }

    fn request_quit(&mut self, ctx: &egui::Context) {
        if self.has_active_actions() && !self.confirm_quit {
            self.show_main_window(ctx);
            self.active_modal = Some(ActiveModal::QuitGuard);
        } else {
            self.confirm_quit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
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
                        self.show_popover = !self.show_popover;
                        self.profile_store
                            .set_menu_bar_visible(self.show_popover, self.rt.handle());
                    }
                    TrayAction::OpenMainWindow => {
                        self.show_main_window(ctx);
                    }
                    TrayAction::NewProfile => {
                        self.open_new_profile(ctx);
                    }
                    TrayAction::OpenSettings => {
                        self.show_main_window(ctx);
                        self.active_modal = Some(ActiveModal::Settings);
                    }
                    TrayAction::Quit => {
                        self.request_quit(ctx);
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

    fn handle_shortcuts_and_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.confirm_quit {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.main_window_visible = false;
            self.profile_store
                .set_main_window_visible(false, self.rt.handle());
        }

        let (cmd_n, cmd_r, cmd_l, cmd_comma, cmd_q) = ctx.input(|i| {
            let cmd = Modifiers::COMMAND;
            (
                i.key_pressed(Key::N) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::R) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::L) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::Comma) && i.modifiers.matches_logically(cmd),
                i.key_pressed(Key::Q) && i.modifiers.matches_logically(cmd),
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
            self.show_main_window(ctx);
            self.active_modal = Some(ActiveModal::Settings);
        }
        if cmd_q {
            self.request_quit(ctx);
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
    }

    pub fn render_popover_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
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
                self.show_popover = false;
                self.profile_store
                    .set_menu_bar_visible(false, self.rt.handle());
                self.show_main_window(&ctx);
            }
            PopoverIntent::OpenNewProfile => {
                self.show_popover = false;
                self.profile_store
                    .set_menu_bar_visible(false, self.rt.handle());
                self.open_new_profile(&ctx);
            }
            PopoverIntent::OpenContainers(_) => {
                self.show_popover = false;
                self.profile_store
                    .set_menu_bar_visible(false, self.rt.handle());
                self.show_main_window(&ctx);
            }
            PopoverIntent::Quit => {
                self.show_popover = false;
                self.profile_store
                    .set_menu_bar_visible(false, self.rt.handle());
                self.request_quit(&ctx);
            }
        }
    }
}

impl eframe::App for ColimaUiApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.enable_tray && !self.tray_init_attempted {
            self.tray_init_attempted = true;
            match TrayController::initialize(ctx) {
                Ok(controller) => self.tray = Some(controller),
                Err(err) => tracing::warn!("Tray icon unavailable: {err}"),
            }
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
        self.handle_shortcuts_and_close(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_root_ui(ui);

        if self.show_popover {
            let ctx = ui.ctx().clone();
            let popover_id = ViewportId::from_hash_of("colima_menubar_popover");
            let builder = ViewportBuilder::default()
                .with_title("Colima UI")
                .with_inner_size([360.0, 600.0])
                .with_min_inner_size([360.0, 600.0])
                .with_always_on_top();

            ctx.show_viewport_immediate(popover_id, builder, |ui, _class| {
                if ui.ctx().input(|i| i.viewport().close_requested()) {
                    ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    self.show_popover = false;
                    self.profile_store
                        .set_menu_bar_visible(false, self.rt.handle());
                    return;
                }
                self.render_popover_ui(ui);
            });
        }
    }
}
