//! Dev-only visual capture: renders every screen to PNG for manual review.
//!
//! Run with:
//!   cargo test --test ui_snapshot_capture -- --ignored --nocapture
//!
//! Images land in `build/ui-snapshots/<phase>/`. The directory is gitignored.

mod common;

use std::collections::HashSet;
use std::path::PathBuf;

use colima_ui::core::settings::AppearanceMode;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::{DockerImage, PullProgress};
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::stores::profile_store::{ProfileTab, SidebarSelection};
use colima_ui::ui::app::ColimaUiApp;
use colima_ui::ui::containers_view::ContainerInspectorTab;
use colima_ui::ui::sheets::{
    ActiveModal, DestructiveActionKind, DestructiveConfirmation, ImageInspectSheetState,
    NewProfileSheetState, RunContainerSheetState, TagImageSheetState,
};
use common::make_test_app;
use egui_kittest::Harness;

const PHASE: &str = match option_env!("SNAPSHOT_PHASE") { Some(p) => p, None => "latest" };

#[derive(Clone, Copy, PartialEq)]
enum View {
    Root,
    Popover,
}

struct ShotState {
    app: ColimaUiApp,
    view: View,
}

fn capture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("build/ui-snapshots")
        .join(PHASE)
}

fn save(harness: &mut Harness<'_, ShotState>, name: &str) {
    harness.run_steps(2);
    let image = harness.render().expect("render snapshot");
    let dir = capture_dir();
    std::fs::create_dir_all(&dir).expect("create snapshot dir");
    let path = dir.join(format!("{name}.png"));
    image.save(&path).unwrap_or_else(|e| panic!("save {path:?}: {e}"));
    println!("wrote {}", path.display());
}

fn build_harness(
    app: ColimaUiApp,
    size: egui::Vec2,
    points_per_pixel: f32,
) -> Harness<'static, ShotState> {
    Harness::builder()
        .with_size(size)
        .with_pixels_per_point(points_per_pixel)
        .allow_missing_glyphs()
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::new())
        .with_context_setup(|ctx| {
            ctx.set_fonts(colima_ui::core::theme::font_definitions());
        })
        .build_ui_state(
            |ui, state: &mut ShotState| match state.view {
                View::Root => state.app.render_root_ui(ui),
                View::Popover => state.app.render_popover_ui(ui),
            },
            ShotState { app, view: View::Root },
        )
}

fn set_mode(harness: &mut Harness<'_, ShotState>, mode: AppearanceMode) {
    harness
        .state_mut()
        .app
        .settings
        .lock()
        .unwrap()
        .set_appearance_mode(mode);
}

fn populate(app: &mut ColimaUiApp) {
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
        app.profile_store
            .write_config("cpu: 2\nmemory: 4\n", "default")
            .await
            .unwrap();
    });

    {
        let mut st = app.profile_store.state();
        st.status_by_profile.insert(
            "default".to_string(),
            ColimaStatus {
                display_name: Some("colima".to_string()),
                driver: Some("macOS Virtualization.Framework".to_string()),
                arch: Some("aarch64".to_string()),
                runtime: Some("docker".to_string()),
                mount_type: Some("virtiofs".to_string()),
                docker_socket: Some("unix:///tmp/docker.sock".to_string()),
                kubernetes: Some(false),
                cpu: Some(2),
                memory: Some(2_147_483_648),
                disk: Some(107_374_182_400),
                ..Default::default()
            },
        );
        st.docker_contexts = vec![DockerContext {
            name: "colima".to_string(),
            description: None,
            docker_endpoint: None,
            current: true,
            error: None,
        }];
        st.logs_by_profile.insert(
            "default".to_string(),
            vec![
                "$ colima start default".to_string(),
                "INFO starting VM".to_string(),
                "INFO Profile 'default' is running (docker, 2 vCPU, 2 GiB).".to_string(),
            ],
        );
        st.sidebar_selection = Some(SidebarSelection::Overview("default".to_string()));
    }

    app.rt.block_on(async {
        let first_cid = app.container_store.state().containers[0].id.clone();
        app.container_store
            .select_for_inspection(Some(&first_cid))
            .await;
    });
}

fn capture_common(
    harness: &mut Harness<'_, ShotState>,
    label: &str,
    mode: AppearanceMode,
    window_size: egui::Vec2,
) {
    let mode_name = match mode {
        AppearanceMode::Light => "light",
        AppearanceMode::Dark => "dark",
        AppearanceMode::System => "system",
    };
    let prefix = format!("{label}_{mode_name}");
    set_mode(harness, mode);

    // Overview: running / stopped / broken profiles.
    {
        let app = &mut harness.state_mut().app;
        app.profile_store.state().sidebar_selection =
            Some(SidebarSelection::Overview("default".to_string()));
        app.profile_store.state().selected_profile_tab = ProfileTab::Overview;
    }
    save(harness, &format!("{prefix}_overview_running"));

    harness.state_mut().app.profile_store.state().sidebar_selection =
        Some(SidebarSelection::Overview("work".to_string()));
    save(harness, &format!("{prefix}_overview_stopped"));

    harness.state_mut().app.profile_store.state().sidebar_selection =
        Some(SidebarSelection::Overview("legacy".to_string()));
    save(harness, &format!("{prefix}_overview_broken"));

    // Config / Logs tabs of the running profile.
    {
        let app = &mut harness.state_mut().app;
        app.profile_store.state().sidebar_selection =
            Some(SidebarSelection::Overview("default".to_string()));
        app.profile_store.state().selected_profile_tab = ProfileTab::Config;
    }
    harness.run_steps(3);
    save(harness, &format!("{prefix}_config"));

    harness.state_mut().app.profile_store.state().selected_profile_tab = ProfileTab::Logs;
    save(harness, &format!("{prefix}_logs"));

    // Containers: list + inspector tabs.
    harness.state_mut().app.profile_store.state().selected_profile_tab = ProfileTab::Overview;
    harness.state_mut().app.profile_store.state().sidebar_selection =
        Some(SidebarSelection::Containers("default".to_string()));
    // Visiting the stopped profiles above emptied the container store; reload it.
    harness.run_steps(1);
    {
        let app = &harness.state().app;
        app.rt.block_on(async {
            app.container_store.refresh(false).await;
            app.container_store.refresh_stats().await;
            let first_cid = app.container_store.state().containers[0].id.clone();
            app.container_store.select_for_inspection(Some(&first_cid)).await;
        });
    }
    save(harness, &format!("{prefix}_containers_list"));
    for (tab, name) in [
        (ContainerInspectorTab::Logs, "logs"),
        (ContainerInspectorTab::Stats, "stats"),
        (ContainerInspectorTab::Inspect, "inspect"),
        (ContainerInspectorTab::Exec, "exec"),
    ] {
        harness.state_mut().app.main_ui_state.containers.inspector_tab = tab;
        save(harness, &format!("{prefix}_containers_inspector_{name}"));
    }

    // Images & volumes, with pull progress and bulk selection.
    harness.state_mut().app.profile_store.state().sidebar_selection =
        Some(SidebarSelection::Images("default".to_string()));
    {
        let mut st = harness.state_mut().app.image_store.state();
        st.is_pulling = true;
        let mut pp = PullProgress::default();
        pp.ingest("a1b2c3d4e5f6: Downloading [==> ] 12MB/40MB");
        st.pull_progress = Some(pp);
    }
    save(harness, &format!("{prefix}_images"));

    // Modals.
    let sample_img = DockerImage::new(
        "sha256:aaa111222333",
        "nginx",
        "1.25-alpine",
        "42.6MB",
        "2 weeks ago",
    );
    let modals = [
        (
            "modal_new_profile",
            ActiveModal::NewProfile(NewProfileSheetState::default()),
        ),
        (
            "modal_run_container",
            ActiveModal::RunContainer(RunContainerSheetState {
                config: RunContainerConfig {
                    image: "nginx:1.25-alpine".to_string(),
                    ..Default::default()
                },
                context_name: Some("colima".to_string()),
                is_submitting: false,
            }),
        ),
        (
            "modal_tag_image",
            ActiveModal::TagImage(TagImageSheetState {
                image: sample_img.clone(),
                target_reference: "myrepo/nginx:v1".to_string(),
                is_submitting: false,
            }),
        ),
        (
            "modal_image_inspect",
            ActiveModal::ImageInspect(ImageInspectSheetState {
                image: sample_img,
                revealed_env_indices: HashSet::new(),
            }),
        ),
        (
            "modal_confirm_delete",
            ActiveModal::ConfirmDestructive(DestructiveConfirmation::strong(
                "Delete profile 'default'?",
                "This permanently deletes the Colima VM, containers, images, and disk data for 'default'. This action cannot be undone.",
                "default",
                "Delete Profile",
                DestructiveActionKind::DeleteProfile("default".to_string()),
            )),
        ),
        ("modal_settings", ActiveModal::Settings),
        ("modal_quit_guard", ActiveModal::QuitGuard),
    ];
    for (name, modal) in modals {
        harness.state_mut().app.active_modal = Some(modal);
        save(harness, &format!("{prefix}_{name}"));
    }
    harness.state_mut().app.active_modal = None;

    // Popover.
    {
        let app = &mut harness.state_mut().app;
        let running = app.container_store.state().running_containers();
        app.profile_store
            .state()
            .running_containers_by_profile
            .insert("default".to_string(), running);
        app.profile_store.state().sidebar_selection =
            Some(SidebarSelection::Overview("default".to_string()));
    }
    harness.state_mut().view = View::Popover;
    harness.set_size(egui::vec2(360.0, 600.0));
    save(harness, &format!("{prefix}_popover"));
    harness.set_size(window_size);
    harness.state_mut().view = View::Root;
}

#[test]
#[ignore = "renders PNGs for manual visual review"]
fn capture_ui_snapshots() {
    let (mut app, _dir) = make_test_app(false);
    populate(&mut app);
    let mut harness = build_harness(app, egui::vec2(1280.0, 860.0), 2.0);
    capture_common(&mut harness, "default", AppearanceMode::Light, egui::vec2(1280.0, 860.0));
    capture_common(&mut harness, "default", AppearanceMode::Dark, egui::vec2(1280.0, 860.0));
    drop(harness);

    let (mut app, _dir) = make_test_app(false);
    populate(&mut app);
    let mut harness = build_harness(app, egui::vec2(1080.0, 680.0), 2.0);
    capture_common(&mut harness, "min", AppearanceMode::Light, egui::vec2(1080.0, 680.0));
    capture_common(&mut harness, "min", AppearanceMode::Dark, egui::vec2(1080.0, 680.0));
    drop(harness);

    // Onboarding (colima missing) in both the window and the popover.
    let (app, _dir) = make_test_app(true);
    let mut harness = build_harness(app, egui::vec2(1180.0, 760.0), 2.0);
    for (mode, mode_name) in [
        (AppearanceMode::Light, "light"),
        (AppearanceMode::Dark, "dark"),
    ] {
        set_mode(&mut harness, mode);
        harness.state_mut().view = View::Root;
        save(&mut harness, &format!("onboarding_{mode_name}_window"));
        harness.set_size(egui::vec2(360.0, 600.0));
        harness.state_mut().view = View::Popover;
        save(&mut harness, &format!("onboarding_{mode_name}_popover"));
        harness.set_size(egui::vec2(1180.0, 760.0));
    }
}
