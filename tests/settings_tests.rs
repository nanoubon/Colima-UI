use std::path::PathBuf;

use colima_ui::core::launch_at_login::LaunchAtLoginManager;
use colima_ui::core::settings::{AppSettings, AppearanceMode};
use tempfile::tempdir;

#[test]
fn settings_persists_overrides_and_appearance() {
    let dir = tempdir().expect("tempdir");
    let settings_path = dir.path().join("settings.json");
    let plist_path = dir.path().join("com.colimaui.app.plist");

    let mut settings = AppSettings::from_paths(
        settings_path.clone(),
        LaunchAtLoginManager::new(plist_path.clone(), Some(PathBuf::from("/Applications/ColimaUI.app/Contents/MacOS/colima-ui"))),
    );
    assert_eq!(settings.data.appearance_mode, AppearanceMode::Dark);
    assert!(!settings.launch_at_login);

    settings.set_colima_path_override("/custom/colima".to_string());
    settings.set_docker_path_override("/custom/docker".to_string());
    settings.set_appearance_mode(AppearanceMode::Light);
    settings.set_launch_at_login(true);

    assert!(settings.launch_at_login);
    assert!(plist_path.exists());

    let reloaded = AppSettings::from_paths(
        settings_path,
        LaunchAtLoginManager::new(plist_path.clone(), Some(PathBuf::from("/Applications/ColimaUI.app/Contents/MacOS/colima-ui"))),
    );
    assert_eq!(reloaded.data.colima_path_override, "/custom/colima");
    assert_eq!(reloaded.data.docker_path_override, "/custom/docker");
    assert_eq!(reloaded.data.appearance_mode, AppearanceMode::Light);
    assert!(reloaded.launch_at_login);
}
