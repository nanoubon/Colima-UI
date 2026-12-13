use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::models::profile::{ColimaProfile, ProfileStatus};

const TRAY_ICON_PNG: &[u8] = include_bytes!("../../assets/tray_icon.png");

#[derive(Debug, Clone)]
pub enum TrayAction {
    TogglePopover,
    OpenMainWindow,
    NewProfile,
    OpenSettings,
    Quit,
    StartProfile(String),
    StopProfile(String),
    RestartProfile(String),
}

/// Manages the native macOS menu bar status item (`tray-icon`) and its dynamic menu.
pub struct TrayController {
    tray_icon: TrayIcon,
    action_rx: Receiver<TrayAction>,
    open_popover_id: MenuId,
    open_window_id: MenuId,
    new_profile_id: MenuId,
    settings_id: MenuId,
    quit_id: MenuId,
    profile_actions: HashMap<MenuId, TrayAction>,
    last_profile_signature: Vec<(String, ProfileStatus)>,
}

impl TrayController {
    pub fn initialize(ctx: &egui::Context) -> Result<Self, String> {
        let icon = load_tray_icon()?;
        let menu = Menu::new();
        let open_popover = MenuItem::new("Toggle Menu Bar Popover", true, None);
        let open_window = MenuItem::new("Open Main Window", true, None);
        let new_profile = MenuItem::new("New Profile…", true, None);
        let settings = MenuItem::new("Settings…", true, None);
        let quit = MenuItem::new("Quit Colima UI", true, None);

        let open_popover_id = open_popover.id().clone();
        let open_window_id = open_window.id().clone();
        let new_profile_id = new_profile.id().clone();
        let settings_id = settings.id().clone();
        let quit_id = quit.id().clone();

        let _ = menu.append_items(&[
            &open_popover,
            &open_window,
            &new_profile,
            &PredefinedMenuItem::separator(),
            &settings,
            &quit,
        ]);

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Colima UI")
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Failed to create tray icon: {e}"))?;

        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();

        std::thread::Builder::new()
            .name("colima-tray-listener".to_string())
            .spawn(move || {
                let menu_rx = MenuEvent::receiver();
                let tray_rx = TrayIconEvent::receiver();
                loop {
                    let mut woke = false;
                    while let Ok(ev) = tray_rx.try_recv() {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = ev
                        {
                            let _ = tx.send(TrayAction::TogglePopover);
                            woke = true;
                        }
                    }
                    while let Ok(ev) = menu_rx.try_recv() {
                        let _ = tx.send(TrayAction::StartProfile(format!("__raw_menu__:{}", ev.id.0)));
                        woke = true;
                    }
                    if woke {
                        ctx_clone.request_repaint();
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            })
            .map_err(|e| format!("Failed to spawn tray listener: {e}"))?;

        Ok(Self {
            tray_icon,
            action_rx: rx,
            open_popover_id,
            open_window_id,
            new_profile_id,
            settings_id,
            quit_id,
            profile_actions: HashMap::new(),
            last_profile_signature: Vec::new(),
        })
    }

    pub fn sync_profiles(&mut self, profiles: &[ColimaProfile]) {
        let signature: Vec<(String, ProfileStatus)> =
            profiles.iter().map(|p| (p.name.clone(), p.status)).collect();
        if signature == self.last_profile_signature {
            return;
        }
        self.last_profile_signature = signature;
        self.profile_actions.clear();

        let menu = Menu::new();
        let open_popover = MenuItem::with_id(
            self.open_popover_id.clone(),
            "Toggle Menu Bar Popover",
            true,
            None,
        );
        let open_window = MenuItem::with_id(
            self.open_window_id.clone(),
            "Open Main Window",
            true,
            None,
        );
        let new_profile =
            MenuItem::with_id(self.new_profile_id.clone(), "New Profile…", true, None);
        let _ = menu.append_items(&[
            &open_popover,
            &open_window,
            &new_profile,
            &PredefinedMenuItem::separator(),
        ]);

        for profile in profiles {
            let sub = Submenu::new(
                format!("{} ({})", profile.name, profile.status.as_str()),
                true,
            );
            if profile.is_running() {
                let restart_item = MenuItem::new("Restart", true, None);
                let stop_item = MenuItem::new("Stop", true, None);
                self.profile_actions.insert(
                    restart_item.id().clone(),
                    TrayAction::RestartProfile(profile.name.clone()),
                );
                self.profile_actions.insert(
                    stop_item.id().clone(),
                    TrayAction::StopProfile(profile.name.clone()),
                );
                let _ = sub.append_items(&[&restart_item, &stop_item]);
            } else {
                let start_item = MenuItem::new("Start", true, None);
                self.profile_actions.insert(
                    start_item.id().clone(),
                    TrayAction::StartProfile(profile.name.clone()),
                );
                let _ = sub.append(&start_item);
            }
            let _ = menu.append(&sub);
        }

        if !profiles.is_empty() {
            let _ = menu.append(&PredefinedMenuItem::separator());
        }
        let settings = MenuItem::with_id(self.settings_id.clone(), "Settings…", true, None);
        let quit = MenuItem::with_id(self.quit_id.clone(), "Quit Colima UI", true, None);
        let _ = menu.append_items(&[&settings, &quit]);

        self.tray_icon.set_menu(Some(Box::new(menu)));
    }

    pub fn poll_actions(&self) -> Vec<TrayAction> {
        let mut out = Vec::new();
        while let Ok(raw) = self.action_rx.try_recv() {
            match raw {
                TrayAction::TogglePopover => out.push(TrayAction::TogglePopover),
                TrayAction::StartProfile(tag) if tag.starts_with("__raw_menu__:") => {
                    let raw_id = MenuId::new(tag.trim_start_matches("__raw_menu__:"));
                    if raw_id == self.open_popover_id {
                        out.push(TrayAction::TogglePopover);
                    } else if raw_id == self.open_window_id {
                        out.push(TrayAction::OpenMainWindow);
                    } else if raw_id == self.new_profile_id {
                        out.push(TrayAction::NewProfile);
                    } else if raw_id == self.settings_id {
                        out.push(TrayAction::OpenSettings);
                    } else if raw_id == self.quit_id {
                        out.push(TrayAction::Quit);
                    } else if let Some(action) = self.profile_actions.get(&raw_id) {
                        out.push(action.clone());
                    }
                }
                other => out.push(other),
            }
        }
        out
    }
}

fn load_tray_icon() -> Result<Icon, String> {
    let decoded = image::load_from_memory(TRAY_ICON_PNG)
        .map_err(|e| format!("Failed to decode tray_icon.png: {e}"))?
        .to_rgba8();
    let width = decoded.width();
    let height = decoded.height();
    Icon::from_rgba(decoded.into_raw(), width, height)
        .map_err(|e| format!("Failed to build tray icon: {e}"))
}
