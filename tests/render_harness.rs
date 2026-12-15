//! Renders app screens to PNG (headless wgpu) for visual comparison against the design mockup.
//! Run: `COLIMA_RENDER_DIR=/some/dir cargo test --test render_harness -- --ignored`
//! Compare: `python3 scripts/ui_compare.py design-system/colima-ui/pages/overview-mockup.png <dir>/overview-light.png`

mod common;

use std::collections::HashSet;
use std::path::PathBuf;

use colima_ui::core::settings::AppearanceMode;
use colima_ui::core::theme::font_definitions;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::{DockerImage, PullProgress};
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::stores::profile_store::{ProfileTab, SidebarSelection};
use colima_ui::ui::app::ColimaUiApp;
use colima_ui::ui::sheets::{
    ActiveModal, DestructiveActionKind, DestructiveConfirmation, ImageInspectSheetState,
    NewProfileSheetState, RunContainerSheetState, TagImageSheetState,
};
use common::make_test_app;
use egui_kittest::Harness;

/// The mockup's window content size, in points (rendered at 1x to match the mockup pixels).
const WINDOW: egui::Vec2 = egui::vec2(1369.0, 1095.0);
const POPOVER: egui::Vec2 = egui::vec2(360.0, 600.0);
const KITTEST_MARGIN: f32 = 8.0;

fn out_dir() -> PathBuf {
    let dir = std::env::var("COLIMA_RENDER_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/ui-renders"));
    std::fs::create_dir_all(&dir).expect("create render dir");
    dir
}

/// Renders one scene to `<out_dir>/<name>.png`; returns kittest's accessibility failures, if any.
fn render(name: &str, size: egui::Vec2, mut draw: impl FnMut(&mut egui::Ui)) -> Option<String> {
    // Fonts must be registered before the first frame that uses the bold heading family.
    let mut fonts_ready = false;
    let mut harness = Harness::builder()
        // kittest wraps `build_ui` content in an 8px outer margin; eframe gives the app the bare
        // window. Render 16px larger and crop that margin so the content gets exactly `size`.
        .with_size(size + egui::Vec2::splat(2.0 * KITTEST_MARGIN))
        .with_pixels_per_point(1.0)
        .wgpu()
        .with_accessibility_check(false) // checked below, so one run reports every scene
        .build_ui(|ui| {
            if !fonts_ready {
                ui.ctx().set_fonts(font_definitions());
                // Same glyph fallback eframe installs in the app (`system_fonts` feature).
                ui.ctx().add_font_provider(std::sync::Arc::new(
                    egui_system_font_provider::SystemFontProvider::new(),
                ));
                fonts_ready = true;
                return;
            }
            draw(ui)
        });
    // Fixed step count: the app requests repaints for polling, so `run()` would never settle.
    for _ in 0..4 {
        harness.step();
    }
    let full = harness.render().expect("render");
    let m = KITTEST_MARGIN as u32;
    let image = image::imageops::crop_imm(&full, m, m, size.x as u32, size.y as u32).to_image();
    let path = out_dir().join(format!("{name}.png"));
    image.save(&path).expect("save png");
    println!("rendered {}", path.display());
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| harness.check_accessibility()))
        .err()
        .map(|e| {
            let msg = e.downcast_ref::<String>().cloned().unwrap_or_default();
            format!("[{name}] {msg}")
        })
}

/// State matching the mockup: one stopped `dev` profile on docker.
fn mockup_app(mode: AppearanceMode) -> (ColimaUiApp, tempfile::TempDir) {
    let (app, dir) = make_test_app(false);
    app.settings.lock().unwrap().set_appearance_mode(mode);
    {
        let mut st = app.profile_store.state();
        let mut dev = ColimaProfile::new("dev", ProfileStatus::Stopped);
        dev.arch = Some("aarch64".into());
        dev.cpus = Some(2);
        dev.memory = Some(4 * 1024 * 1024 * 1024);
        dev.disk = Some(45 * 1024 * 1024 * 1024);
        dev.runtime = Some("docker".into());
        dev.kubernetes = Some(false);
        st.profiles = vec![dev];
        st.docker_contexts = ["default", "colima-dev"]
            .into_iter()
            .map(|name| DockerContext {
                name: name.into(),
                description: None,
                docker_endpoint: None,
                current: name == "default",
                error: None,
            })
            .collect();
        st.sidebar_selection = Some(SidebarSelection::Overview("dev".into()));
        st.selected_profile_tab = ProfileTab::Overview;
    }
    (app, dir)
}

/// Fixture-backed app with a running `default` profile, containers and images loaded.
fn populated_app(mode: AppearanceMode) -> (ColimaUiApp, tempfile::TempDir) {
    let (app, dir) = make_test_app(false);
    app.settings.lock().unwrap().set_appearance_mode(mode);
    app.rt.block_on(async {
        app.profile_store.refresh(false).await;
        let engine = app
            .profile_store
            .engine_for_profile(&ColimaProfile::new("default", ProfileStatus::Running));
        app.container_store.configure(Some("default"), Some(engine.clone()));
        app.container_store.refresh(false).await;
        app.container_store.refresh_stats().await;
        let active = app.container_store.state().active_container_images();
        app.image_store.configure(Some("default"), Some(engine));
        app.image_store.refresh(active, false).await;
    });
    {
        let mut st = app.profile_store.state();
        st.status_by_profile.insert(
            "default".into(),
            ColimaStatus {
                display_name: Some("colima".into()),
                driver: Some("macOS Virtualization.Framework".into()),
                arch: Some("aarch64".into()),
                runtime: Some("docker".into()),
                mount_type: Some("virtiofs".into()),
                docker_socket: Some("unix:///Users/dev/.colima/default/docker.sock".into()),
                kubernetes: Some(false),
                cpu: Some(2),
                memory: Some(2_147_483_648),
                disk: Some(107_374_182_400),
                ..Default::default()
            },
        );
        st.logs_by_profile.insert(
            "default".into(),
            vec!["$ colima start default".into(), "INFO starting colima".into(), "INFO done".into()],
        );
        let running = app.container_store.state().running_containers();
        st.running_containers_by_profile.insert("default".into(), running);
    }
    (app, dir)
}

#[test]
#[ignore = "renders PNGs with wgpu; run explicitly"]
fn render_all_scenes() {
    let mut failures: Vec<String> = Vec::new();
    for (mode, suffix) in [(AppearanceMode::Light, "light"), (AppearanceMode::Dark, "dark")] {
        let (mut app, _d) = mockup_app(mode);
        failures.extend(render(&format!("overview-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));
        // The app's minimum window size: nothing may clip or break mid-word.
        failures.extend(render(&format!("overview-narrow-{suffix}"), egui::vec2(1280.0, 720.0), |ui| {
            app.render_root_ui(ui)
        }));
        // Right after "Create & Start": the new profile is selected on its Logs tab.
        app.profile_store.begin_create(&colima_ui::models::profile_create::ProfileCreateConfig {
            name: "new-vm".to_string(),
            ..Default::default()
        });
        app.profile_store.state().in_flight_profiles.insert("new-vm".to_string());
        failures.extend(render(&format!("creating-profile-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));

        let (mut app, _d) = populated_app(mode);
        for (tab, name) in [
            (ProfileTab::Overview, "running-overview"),
            (ProfileTab::Config, "config"),
            (ProfileTab::Logs, "logs"),
        ] {
            {
                let mut st = app.profile_store.state();
                st.sidebar_selection = Some(SidebarSelection::Overview("default".into()));
                st.selected_profile_tab = tab;
            }
            failures.extend(render(&format!("{name}-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));
        }

        app.profile_store.state().sidebar_selection = Some(SidebarSelection::Containers("default".into()));
        failures.extend(render(&format!("containers-full-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));
        let first = app.container_store.state().containers[0].id.clone();
        app.rt.block_on(app.container_store.select_for_inspection(Some(&first)));
        failures.extend(render(&format!("containers-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));

        app.profile_store.state().sidebar_selection = Some(SidebarSelection::Images("default".into()));
        {
            let mut img = app.image_store.state();
            img.is_pulling = true;
            let mut pp = PullProgress::default();
            pp.ingest("a1b2c3d4e5f6: Downloading [==> ] 12MB/40MB");
            img.pull_progress = Some(pp);
        }
        failures.extend(render(&format!("images-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));

        failures.extend(render(&format!("popover-{suffix}"), POPOVER, |ui| app.render_popover_ui(ui)));

        let sample = DockerImage::new("sha256:aaa111222333", "nginx", "1.25-alpine", "42.6MB", "2 weeks ago");
        let modals = [
            ("sheet-new-profile", ActiveModal::NewProfile(NewProfileSheetState::default())),
            (
                "sheet-run-container",
                ActiveModal::RunContainer(RunContainerSheetState {
                    config: RunContainerConfig { image: "nginx:1.25-alpine".into(), ..Default::default() },
                    context_name: Some("colima".into()),
                    is_submitting: false,
                }),
            ),
            (
                "sheet-tag-image",
                ActiveModal::TagImage(TagImageSheetState {
                    image: sample.clone(),
                    target_reference: "myrepo/nginx:v1".into(),
                    is_submitting: false,
                }),
            ),
            (
                "sheet-image-inspect",
                ActiveModal::ImageInspect(ImageInspectSheetState { image: sample, revealed_env_indices: HashSet::new() }),
            ),
            (
                "sheet-confirm-delete",
                ActiveModal::ConfirmDestructive(DestructiveConfirmation::strong(
                    "Delete profile 'default'?",
                    "Confirm deletion",
                    "default",
                    "Delete",
                    DestructiveActionKind::DeleteProfile("default".into()),
                )),
            ),
            ("sheet-settings", ActiveModal::Settings),
        ];
        for (name, modal) in modals {
            app.active_modal = Some(modal);
            failures.extend(render(&format!("{name}-{suffix}"), WINDOW, |ui| app.render_root_ui(ui)));
        }
        app.active_modal = None;

        let (mut onboarding, _d) = make_test_app(true);
        onboarding.settings.lock().unwrap().set_appearance_mode(mode);
        failures.extend(render(&format!("onboarding-{suffix}"), WINDOW, |ui| onboarding.render_root_ui(ui)));
    }
    assert!(failures.is_empty(), "accessibility failures:\n{}", failures.join("\n"));
}
