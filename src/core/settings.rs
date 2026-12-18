use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::launch_at_login::LaunchAtLoginManager;

/// User-selectable color appearance mode for Colima windows and menu bar popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AppearanceMode {
    #[default]
    Dark,
    Light,
    System,
}

impl AppearanceMode {
    pub const ALL: [AppearanceMode; 3] = [Self::Dark, Self::Light, Self::System];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    pub const fn cycle_next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::System,
            Self::System => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettingsData {
    pub colima_path_override: String,
    pub docker_path_override: String,
    pub appearance_mode: AppearanceMode,
}

impl Default for AppSettingsData {
    fn default() -> Self {
        Self {
            colima_path_override: String::new(),
            docker_path_override: String::new(),
            appearance_mode: AppearanceMode::Dark,
        }
    }
}

/// Stores user-configurable application settings such as CLI binary paths, Launch at Login, and appearance mode.
pub struct AppSettings {
    pub data: AppSettingsData,
    pub launch_at_login: bool,
    pub launch_at_login_error: Option<String>,
    settings_path: PathBuf,
    launch_at_login_manager: LaunchAtLoginManager,
}

impl AppSettings {
    pub fn live() -> Self {
        // Keep the original support directory so upgrades retain user preferences.
        let settings_path = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("ColimaUI")
            .join("settings.json");
        Self::from_paths(settings_path, LaunchAtLoginManager::live())
    }

    pub fn from_paths(settings_path: PathBuf, launch_at_login_manager: LaunchAtLoginManager) -> Self {
        let data = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<AppSettingsData>(&raw).ok())
            .unwrap_or_default();
        let launch_at_login = launch_at_login_manager.is_enabled();

        Self {
            data,
            launch_at_login,
            launch_at_login_error: None,
            settings_path,
            launch_at_login_manager,
        }
    }

    pub fn save(&self) {
        if let Some(parent) = self.settings_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.data) {
            let _ = std::fs::write(&self.settings_path, json);
        }
    }

    pub fn set_colima_path_override(&mut self, value: String) {
        if self.data.colima_path_override != value {
            self.data.colima_path_override = value;
            self.save();
        }
    }

    pub fn set_docker_path_override(&mut self, value: String) {
        if self.data.docker_path_override != value {
            self.data.docker_path_override = value;
            self.save();
        }
    }

    pub fn set_appearance_mode(&mut self, mode: AppearanceMode) {
        if self.data.appearance_mode != mode {
            self.data.appearance_mode = mode;
            self.save();
        }
    }

    pub fn set_launch_at_login(&mut self, enabled: bool) {
        match self.launch_at_login_manager.set_enabled(enabled) {
            Ok(()) => {
                self.launch_at_login_error = None;
                self.refresh_launch_at_login_status();
            }
            Err(err) => {
                tracing::error!("Failed to update Launch at Login: {err}");
                self.launch_at_login_error = Some(err);
                self.refresh_launch_at_login_status();
            }
        }
    }

    pub fn refresh_launch_at_login_status(&mut self) {
        self.launch_at_login = self.launch_at_login_manager.is_enabled();
    }

    pub fn dismiss_launch_at_login_error(&mut self) {
        self.launch_at_login_error = None;
    }
}
