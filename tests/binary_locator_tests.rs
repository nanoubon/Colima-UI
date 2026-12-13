use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use colima_ui::core::binary_locator::{BinaryKind, BinaryLocating, BinaryLocator};

#[test]
fn prefers_homebrew_before_usr_local() {
    let executable_paths: HashSet<String> = [
        "/opt/homebrew/bin/colima".to_string(),
        "/usr/local/bin/colima".to_string(),
    ]
    .into_iter()
    .collect();

    let locator = BinaryLocator::new(
        Arc::new(|_| None),
        vec![
            "/opt/homebrew/bin".to_string(),
            "/usr/local/bin".to_string(),
        ],
        Arc::new(move |p| executable_paths.contains(p)),
    );

    assert_eq!(
        locator.locate(BinaryKind::Colima),
        Some(PathBuf::from("/opt/homebrew/bin/colima"))
    );
}

#[test]
fn falls_back_to_usr_local_when_missing_from_homebrew() {
    let executable_paths: HashSet<String> = ["/usr/local/bin/docker".to_string()]
        .into_iter()
        .collect();

    let locator = BinaryLocator::new(
        Arc::new(|_| None),
        vec![
            "/opt/homebrew/bin".to_string(),
            "/usr/local/bin".to_string(),
        ],
        Arc::new(move |p| executable_paths.contains(p)),
    );

    assert_eq!(
        locator.locate(BinaryKind::Docker),
        Some(PathBuf::from("/usr/local/bin/docker"))
    );
    assert_eq!(locator.locate(BinaryKind::Colima), None);
}

#[test]
fn uses_valid_user_override_before_default_directories() {
    let executable_paths: HashSet<String> = [
        "/custom/bin/colima".to_string(),
        "/opt/homebrew/bin/colima".to_string(),
    ]
    .into_iter()
    .collect();

    let locator = BinaryLocator::new(
        Arc::new(|kind| {
            if kind == BinaryKind::Colima {
                Some("  /custom/bin/colima  ".to_string())
            } else {
                None
            }
        }),
        vec![
            "/opt/homebrew/bin".to_string(),
            "/usr/local/bin".to_string(),
        ],
        Arc::new(move |p| executable_paths.contains(p)),
    );

    assert_eq!(
        locator.locate(BinaryKind::Colima),
        Some(PathBuf::from("/custom/bin/colima"))
    );
}

#[test]
fn ignores_non_executable_override_and_falls_back() {
    let executable_paths: HashSet<String> = ["/opt/homebrew/bin/colima".to_string()]
        .into_iter()
        .collect();

    let locator = BinaryLocator::new(
        Arc::new(|kind| {
            if kind == BinaryKind::Colima {
                Some("/does/not/exist/colima".to_string())
            } else {
                None
            }
        }),
        vec![
            "/opt/homebrew/bin".to_string(),
            "/usr/local/bin".to_string(),
        ],
        Arc::new(move |p| executable_paths.contains(p)),
    );

    assert_eq!(
        locator.locate(BinaryKind::Colima),
        Some(PathBuf::from("/opt/homebrew/bin/colima"))
    );
}

#[test]
fn locate_all_reflects_available_and_missing_binaries() {
    let executable_paths: HashSet<String> = ["/opt/homebrew/bin/colima".to_string()]
        .into_iter()
        .collect();

    let locator = BinaryLocator::new(
        Arc::new(|_| None),
        vec![
            "/opt/homebrew/bin".to_string(),
            "/usr/local/bin".to_string(),
        ],
        Arc::new(move |p| executable_paths.contains(p)),
    );

    let resolution = locator.locate_all();
    assert!(resolution.is_colima_available());
    assert!(!resolution.is_docker_available());
}
