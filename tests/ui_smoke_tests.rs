mod common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use colima_ui::core::launch_at_login::LaunchAtLoginManager;
use colima_ui::core::settings::{AppSettings, AppearanceMode};
use colima_ui::core::theme::ColimaPalette;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::{DockerImage, PullProgress};
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::services::colima_service::ColimaService;
use colima_ui::stores::container_store::ContainerStore;
use colima_ui::stores::image_store::ImageStore;
use colima_ui::stores::profile_store::{ProfileStore, ProfileTab, SidebarSelection};
use colima_ui::ui::app::ColimaUiApp;
use colima_ui::ui::containers_view::ContainerInspectorTab;
use colima_ui::ui::sheets::{
    ActiveModal, DestructiveActionKind, DestructiveConfirmation, ImageInspectSheetState,
    NewProfileSheetState, RunContainerSheetState, TagImageSheetState,
};
use common::{load_fixture, MockBinaryLocator, MockRunner};
use egui::RawInput;
use tempfile::tempdir;

fn make_test_app(missing_colima: bool) -> (ColimaUiApp, tempfile::TempDir) {
    let dir = tempdir().expect("tempdir");
    let settings = Arc::new(Mutex::new(AppSettings::from_paths(
        dir.path().join("settings.json"),
        LaunchAtLoginManager::new(
            dir.path().join("test.plist"),
            Some(PathBuf::from("/tmp/colima-ui")),
        ),
    )));

    let ps_raw = load_fixture("docker-ps.jsonl");
    let stats_raw = load_fixture("docker-stats.jsonl");
    let inspect_raw = load_fixture("docker-inspect.json");
    let images_raw = load_fixture("docker-images.jsonl");
    let history_raw = load_fixture("docker-history.jsonl");
    let df_raw = load_fixture("docker-system-df.jsonl");
    let list_raw = load_fixture("colima-list.jsonl");
    let status_raw = load_fixture("colima-status.json");
    let ctx_raw = load_fixture("docker-context-ls.jsonl");

    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if inv.arguments.first().map(String::as_str) == Some("list") {
            return Ok(list_raw.clone());
        }
        if inv.arguments.first().map(String::as_str) == Some("status") {
            return Ok(status_raw.clone());
        }
        if inv.arguments.starts_with(&["context".to_string(), "ls".to_string()]) {
            return Ok(ctx_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "ps") {
            return Ok(ps_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "stats") {
            return Ok(stats_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "inspect") {
            return Ok(inspect_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "images") {
            return Ok(images_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "history") {
            return Ok(history_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "df") {
            return Ok(df_raw.clone());
        }
        Ok(String::new())
    });

    let locator = if missing_colima {
        MockBinaryLocator::with_paths(None, None)
    } else {
        MockBinaryLocator::default_live()
    };

    let service = Arc::new(ColimaService::new(
        runner.clone(),
        locator.clone(),
        dir.path().to_path_buf(),
    ));
    let profile_store = ProfileStore::new(service, locator, runner);
    let container_store = ContainerStore::new(Duration::from_secs(60), None);
    let image_store = ImageStore::new(Duration::from_secs(60), None);

    let app = ColimaUiApp::with_stores(
        profile_store,
        container_store,
        image_store,
        settings,
        false,
    );
    (app, dir)
}

fn run_frame(ctx: &egui::Context, size: egui::Vec2, f: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, f);
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
}

fn relative_luminance(c: egui::Color32) -> f64 {
    fn channel(v: u8) -> f64 {
        let s = f64::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

fn composite_over(fg: egui::Color32, bg: egui::Color32) -> egui::Color32 {
    // egui::Color32 stores premultiplied RGBA channels: out = fg + bg * (1 - fg.a).
    let a = f64::from(fg.a()) / 255.0;
    let r = (f64::from(fg.r()) + f64::from(bg.r()) * (1.0 - a))
        .clamp(0.0, 255.0)
        .round() as u8;
    let g = (f64::from(fg.g()) + f64::from(bg.g()) * (1.0 - a))
        .clamp(0.0, 255.0)
        .round() as u8;
    let b = (f64::from(fg.b()) + f64::from(bg.b()) * (1.0 - a))
        .clamp(0.0, 255.0)
        .round() as u8;
    egui::Color32::from_rgb(r, g, b)
}

fn contrast_ratio(fg: egui::Color32, bg: egui::Color32) -> f64 {
    let fg_solid = composite_over(fg, bg);
    let l1 = relative_luminance(fg_solid);
    let l2 = relative_luminance(bg);
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

#[test]
fn palette_meets_wcag_aa_contrast_in_dark_and_light_modes() {
    for (mode_name, p) in [("dark", ColimaPalette::dark()), ("light", ColimaPalette::light())] {
        let text_checks = [
            ("text_primary on surface", p.text_primary, p.surface),
            ("text_secondary on surface", p.text_secondary, p.surface),
            ("text_muted on surface", p.text_muted, p.surface),
            ("text_primary on surface_elevated", p.text_primary, p.surface_elevated),
            ("text_secondary on surface_elevated", p.text_secondary, p.surface_elevated),
            ("text_muted on surface_elevated", p.text_muted, p.surface_elevated),
            ("text_primary on surface_inset", p.text_primary, p.surface_inset),
            ("text_secondary on surface_inset", p.text_secondary, p.surface_inset),
            ("text_muted on surface_inset", p.text_muted, p.surface_inset),
            ("white on accent_button", egui::Color32::WHITE, p.accent_button),
            ("white on destructive_button", egui::Color32::WHITE, p.destructive_button),
            ("console_title_text on console_bg", p.console_title_text, p.console_background),
            ("console_muted_text on console_bg", p.console_muted_text, p.console_background),
            ("console_line_number on console_bg", p.console_line_number, p.console_background),
            ("console_body_text on console_bg", p.console_body_text, p.console_background),
            ("console_error_text on console_bg", p.console_error_text, p.console_background),
            ("console_warn_text on console_bg", p.console_warn_text, p.console_background),
            ("console_info_text on console_bg", p.console_info_text, p.console_background),
        ];

        for (label, fg, bg) in text_checks {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 4.5,
                "[{mode_name}] {label} contrast {ratio:.2}:1 is below 4.5:1 ({fg:?} on {bg:?})"
            );
        }

        let chip_tints = [
            ("default", None),
            ("accent", Some(p.accent)),
            ("accent_cyan", Some(p.accent_cyan)),
            ("memory", Some(p.memory_tint)),
            ("disk", Some(p.disk_tint)),
            ("running", Some(p.running_dot)),
            ("warning", Some(p.warning_dot)),
            ("stopped", Some(p.stopped_dot)),
            ("destructive", Some(p.destructive)),
        ];
        for (chip_name, tint) in chip_tints {
            let (fill, fg, _) = p.chip_colors(tint);
            let composed_bg = composite_over(fill, p.surface);
            let ratio = contrast_ratio(fg, composed_bg);
            assert!(
                ratio >= 4.5,
                "[{mode_name}] chip '{chip_name}' contrast {ratio:.2}:1 is below 4.5:1"
            );
        }
    }
}

#[test]
fn headless_ui_renders_all_views_and_modals_in_dark_and_light_modes() {
    for mode in [AppearanceMode::Dark, AppearanceMode::Light] {
        // 1. Onboarding when colima is missing
        let (mut onboarding_app, _dir1) = make_test_app(true);
        onboarding_app
            .settings
            .lock()
            .unwrap()
            .set_appearance_mode(mode);
        let ctx = egui::Context::default();
        run_frame(&ctx, egui::vec2(1180.0, 760.0), |ui| {
            onboarding_app.render_root_ui(ui);
        });
        run_frame(&ctx, egui::vec2(360.0, 600.0), |ui| {
            onboarding_app.render_popover_ui(ui);
        });

        // 2. Full app populated with fixture data
        let (mut app, _dir2) = make_test_app(false);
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
                vec!["$ colima start default".to_string(), "INFO ready".to_string()],
            );
        }

        let ctx = egui::Context::default();

        // Render at both default (1180x760) and minimum supported size (1080x680)
        for window_size in [egui::vec2(1180.0, 760.0), egui::vec2(1080.0, 680.0)] {
            // Profile Overview / Config / Logs tabs
            for tab in [ProfileTab::Overview, ProfileTab::Config, ProfileTab::Logs] {
                {
                    let mut st = app.profile_store.state();
                    st.sidebar_selection = Some(SidebarSelection::Overview("default".to_string()));
                    st.selected_profile_tab = tab;
                }
                run_frame(&ctx, window_size, |ui| {
                    app.render_root_ui(ui);
                });
            }

            // Containers view + all 4 inspector tabs
            {
                app.profile_store.state().sidebar_selection =
                    Some(SidebarSelection::Containers("default".to_string()));
                let first_cid = app.container_store.state().containers[0].id.clone();
                app.rt.block_on(async {
                    app.container_store
                        .select_for_inspection(Some(&first_cid))
                        .await;
                });
            }
            for insp_tab in [
                ContainerInspectorTab::Logs,
                ContainerInspectorTab::Stats,
                ContainerInspectorTab::Inspect,
                ContainerInspectorTab::Exec,
            ] {
                app.main_ui_state.containers.inspector_tab = insp_tab;
                run_frame(&ctx, window_size, |ui| {
                    app.render_root_ui(ui);
                });
            }

            // Images view (with pull progress + volumes)
            {
                app.profile_store.state().sidebar_selection =
                    Some(SidebarSelection::Images("default".to_string()));
                let mut img_st = app.image_store.state();
                img_st.is_pulling = true;
                let mut pp = PullProgress::default();
                pp.ingest("a1b2c3d4e5f6: Downloading [==> ] 12MB/40MB");
                img_st.pull_progress = Some(pp);
            }
            run_frame(&ctx, window_size, |ui| {
                app.render_root_ui(ui);
            });
        }

        // Menu Bar Popover (360x600)
        {
            let mut st = app.profile_store.state();
            let running = app.container_store.state().running_containers();
            st.running_containers_by_profile
                .insert("default".to_string(), running);
        }
        run_frame(&ctx, egui::vec2(360.0, 600.0), |ui| {
            app.render_popover_ui(ui);
        });

        // All modals
        let sample_img = DockerImage::new(
            "sha256:aaa111222333",
            "nginx",
            "1.25-alpine",
            "42.6MB",
            "2 weeks ago",
        );
        let modals = vec![
            ActiveModal::NewProfile(NewProfileSheetState::default()),
            ActiveModal::RunContainer(RunContainerSheetState {
                config: RunContainerConfig {
                    image: "nginx:1.25-alpine".to_string(),
                    ..Default::default()
                },
                context_name: Some("colima".to_string()),
                is_submitting: false,
            }),
            ActiveModal::TagImage(TagImageSheetState {
                image: sample_img.clone(),
                target_reference: "myrepo/nginx:v1".to_string(),
                is_submitting: false,
            }),
            ActiveModal::ImageInspect(ImageInspectSheetState {
                image: sample_img,
                revealed_env_indices: HashSet::new(),
            }),
            ActiveModal::ConfirmDestructive(DestructiveConfirmation::strong(
                "Delete profile 'default'?",
                "Confirm deletion",
                "default",
                "Delete",
                DestructiveActionKind::DeleteProfile("default".to_string()),
            )),
            ActiveModal::Settings,
            ActiveModal::QuitGuard,
        ];
        for modal in modals {
            app.active_modal = Some(modal);
            run_frame(&ctx, egui::vec2(1180.0, 760.0), |ui| {
                app.render_root_ui(ui);
            });
        }

        // Verify Escape closes an active modal
        app.active_modal = Some(ActiveModal::Settings);
        let esc_input = RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1180.0, 760.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(esc_input, |ui| {
            app.render_root_ui(ui);
        });
        out.textures_delta.clear();
        assert!(
            app.active_modal.is_none(),
            "Pressing Escape must dismiss the active modal"
        );

        app.active_modal = None;
        let _unused: HashMap<String, String> = HashMap::new();
    }
}

#[test]
fn sukhumvit_is_primary_proportional_font_when_installed() {
    let fonts = colima_ui::core::theme::font_definitions();
    let proportional = &fonts.families[&egui::FontFamily::Proportional];
    if std::path::Path::new("/System/Library/Fonts/Supplemental/SukhumvitSet.ttc").exists() {
        assert_eq!(proportional[0], "sukhumvit");
        assert_eq!(fonts.font_data["sukhumvit"].index, 2);
        assert_eq!(fonts.families[&colima_ui::core::theme::bold_family()][0], "sukhumvit-bold");
        assert_eq!(fonts.font_data["sukhumvit-bold"].index, 5);
        // Renders Thai text without panicking.
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        run_frame(&ctx, egui::vec2(400.0, 200.0), |ui| {
            ui.label("โปรไฟล์ Colima กำลังทำงาน");
            ui.label(colima_ui::ui::components::heading_text("โปรไฟล์ Colima"));
        });
    } else {
        assert!(!proportional.iter().any(|f| f == "sukhumvit"));
        assert!(fonts.families.contains_key(&colima_ui::core::theme::bold_family()));
    }
}

#[test]
fn custom_controls_expose_screen_reader_labels() {
    use colima_ui::ui::components::{icon_button, launchpad_tile, UiIcon};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let palette = ColimaPalette::light();
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        icon_button(ui, &palette, UiIcon::Refresh, "Refresh profiles", true, None);
        launchpad_tile(ui, &palette, UiIcon::Settings, "Open Shell", "Terminal SSH", true, None);
    });
    output.textures_delta.clear();
    let update = output.platform_output.accesskit_update.take().expect("accesskit tree");
    let button_labels: Vec<String> = update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == egui::accesskit::Role::Button)
        .filter_map(|(_, n)| n.label().map(str::to_owned))
        .collect();
    assert!(button_labels.contains(&"Refresh profiles".to_string()), "{button_labels:?}");
    assert!(button_labels.contains(&"Open Shell".to_string()), "{button_labels:?}");
}
