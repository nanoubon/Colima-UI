mod common;

use std::collections::{HashMap, HashSet};

use colima_ui::core::settings::AppearanceMode;
use colima_ui::core::theme::ColimaPalette;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::{DockerImage, PullProgress};
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::stores::profile_store::{ProfileTab, SidebarSelection};
use colima_ui::ui::containers_view::ContainerInspectorTab;
use colima_ui::ui::sheets::{
    ActiveModal, DestructiveActionKind, DestructiveConfirmation, ImageInspectSheetState,
    NewProfileSheetState, RunContainerSheetState, TagImageSheetState,
};
use common::make_test_app;
use egui::RawInput;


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
fn sky_keeps_the_profile_title_and_glass_cards_readable() {
    for p in [ColimaPalette::light(), ColimaPalette::dark()] {
        for col in 0..=20 {
            let x = col as f32 / 20.0;
            assert_eq!(p.sky_color(x, 1.0), p.canvas_background);
            for row in 0..=50 {
                let y = row as f32 / 50.0;
                let sky = p.sky_color(x, y);
                if y <= 0.18 {
                    assert!(contrast_ratio(egui::Color32::WHITE, sky) >= 4.5, "Title at {x}, {y}");
                }
                if y >= 0.42 {
                    let card = composite_over(p.glass(), sky);
                    for fg in [p.text_primary, p.text_secondary, p.accent_text, p.memory_text] {
                        assert!(contrast_ratio(fg, card) >= 4.5, "{fg:?} on glass at {x}, {y}");
                    }
                }
            }
        }
    }
}

#[test]
fn resource_categories_have_distinct_colors_and_readable_labels() {
    use colima_ui::ui::components::UiIcon;

    for palette in [ColimaPalette::dark(), ColimaPalette::light()] {
        let mut fills = HashSet::new();
        for icon in [UiIcon::Cpu, UiIcon::Memory, UiIcon::Drive, UiIcon::Cube] {
            let tint = icon.tint(&palette);
            let fill = palette.tinted_surface(tint);
            let (chip, label, _) = palette.chip_colors(Some(tint));
            assert_eq!(fill, chip);
            assert_ne!(fill, palette.surface);
            assert!(fills.insert(fill), "Duplicate resource color for {icon:?}");
            for fg in [label, palette.text_primary, palette.text_secondary] {
                assert!(contrast_ratio(fg, fill) >= 4.5, "{icon:?} {fg:?} on {fill:?}");
            }
            assert!(contrast_ratio(label, palette.surface_inset) >= 4.5);
        }
    }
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
            ("on_accent on accent_button", p.on_accent, p.accent_button),
            ("on_destructive on destructive_button", p.on_destructive, p.destructive_button),
            ("text_primary on field_fill", p.text_primary, p.field_fill),
            ("text_primary on canvas", p.text_primary, p.canvas_background),
            ("text_secondary on canvas", p.text_secondary, p.canvas_background),
            ("disabled_text on disabled_fill", p.disabled_text, p.disabled_fill),
            ("accent_text on surface", p.accent_text, p.surface),
            ("running_text on running_fill", p.running_text, p.running_fill),
            ("warning_text on warning_fill", p.warning_text, p.warning_fill),
            ("stopped_text on stopped_fill", p.stopped_text, p.stopped_fill),
            ("destructive on destructive_fill", p.destructive, p.destructive_fill),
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

        let nav_bg = composite_over(p.hero_glow_idle, p.surface);
        assert!(contrast_ratio(p.accent_text, nav_bg) >= 4.5, "{mode_name} selected navigation");

        let selected_bg = composite_over(p.sidebar_selected_fill, p.shell_background);
        let ratio = contrast_ratio(p.text_primary, selected_bg);
        assert!(
            ratio >= 4.5,
            "[{mode_name}] text_primary on selected sidebar row contrast {ratio:.2}:1 is below 4.5:1"
        );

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
                // Bulk-selection toolbar and checkboxes
                let refs: Vec<String> = img_st.images.iter().map(|i| i.removal_reference()).collect();
                img_st.selected_image_refs.extend(refs);
                let names: Vec<String> = img_st.volumes.iter().map(|v| v.name.clone()).collect();
                img_st.selected_volume_names.extend(names);
            }
            run_frame(&ctx, window_size, |ui| {
                app.render_root_ui(ui);
            });
            {
                let mut st = app.image_store.state();
                st.volume_search_text = "no-such-volume".to_string();
                st.search_text = "no-such-image".to_string();
            }
            run_frame(&ctx, window_size, |ui| {
                app.render_root_ui(ui);
            });
            {
                let mut st = app.image_store.state();
                st.volume_search_text.clear();
                st.search_text.clear();
            }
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
fn sf_pro_is_primary_font_with_sukhumvit_thai_fallback() {
    let fonts = colima_ui::core::theme::font_definitions();
    let proportional = &fonts.families[&egui::FontFamily::Proportional];
    let sf_path = std::path::Path::new("/System/Library/Fonts/SFNS.ttf");
    let sukhumvit_path = std::path::Path::new("/System/Library/Fonts/Supplemental/SukhumvitSet.ttc");
    if sf_path.exists() {
        assert_eq!(proportional[0], "sf-pro");
        assert_ne!(fonts.font_data["sf-pro"].tweak.coords, Default::default(), "SF Pro regular must pin the wght axis");
    } else if sukhumvit_path.exists() {
        assert_eq!(proportional[0], "sukhumvit");
    }
    if sukhumvit_path.exists() {
        assert!(proportional.iter().any(|f| f == "sukhumvit"), "Thai fallback missing: {proportional:?}");
        assert_eq!(fonts.font_data["sukhumvit"].index, 2);
        assert_eq!(fonts.font_data["sukhumvit-bold"].index, 5);
        assert!(fonts.families[&colima_ui::core::theme::bold_family()].iter().any(|f| f == "sukhumvit-bold"));
    }
    // Renders Thai text without panicking, on the default and on the bold family.
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts);
    run_frame(&ctx, egui::vec2(400.0, 200.0), |ui| {
        ui.label("โปรไฟล์ Colima กำลังทำงาน");
        ui.label(colima_ui::ui::components::heading_text("โปรไฟล์ Colima"));
    });
}

#[test]
fn every_ui_font_family_exists_and_maps_to_its_weight() {
    use colima_ui::core::theme::{mono_semibold_family, Weight};
    let fonts = colima_ui::core::theme::font_definitions();
    // egui panics on text in an unregistered family, so each must exist even without the fonts.
    for family in [
        Weight::Medium.family(),
        Weight::SemiBold.family(),
        Weight::Bold.family(),
        mono_semibold_family(),
    ] {
        assert!(!fonts.families[&family].is_empty(), "{family:?} has no fonts");
    }
    let sf_exists = std::path::Path::new("/System/Library/Fonts/SFNS.ttf").exists();
    let first = |w: Weight| fonts.families[&w.family()][0].clone();
    if sf_exists {
        assert_eq!(first(Weight::Regular), "sf-pro");
        assert_eq!(first(Weight::Medium), "sf-pro-medium");
        assert_eq!(first(Weight::SemiBold), "sf-pro-semibold");
        assert_eq!(first(Weight::Bold), "sf-pro-bold");
        // Each weight family pins its own wght axis value.
        let coords = |w: Weight| fonts.font_data[w.sf_name()].tweak.coords.clone();
        assert_ne!(coords(Weight::Regular), coords(Weight::Bold));
    }
    if std::path::Path::new("/System/Library/Fonts/SFNSMono.ttf").exists() {
        assert_eq!(fonts.families[&egui::FontFamily::Monospace][0], "sf-mono");
        let semibold = &fonts.font_data[&fonts.families[&mono_semibold_family()][0]];
        assert_ne!(semibold.tweak.coords, Default::default(), "SF Mono semibold must pin the wght axis");
    }
}

#[test]
fn custom_controls_expose_screen_reader_labels() {
    use colima_ui::ui::components::{icon_button, launchpad_tile, segmented_control, UiIcon};
    use egui::accesskit::{Role, Toggled};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let palette = ColimaPalette::light();
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut tab = "Overview";
    let mut output = ctx.run_ui(input, |ui| {
        icon_button(ui, &palette, UiIcon::Refresh, "Refresh profiles", true, None);
        launchpad_tile(ui, &palette, UiIcon::Settings, "Open Shell", "Terminal SSH", true, None);
        segmented_control(ui, &palette, &["Overview", "Logs"], &mut tab, |t| t);
    });
    output.textures_delta.clear();
    let update = output.platform_output.accesskit_update.take().expect("accesskit tree");
    let labels_with = |role: Role| -> Vec<(String, Option<Toggled>)> {
        update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == role)
            .filter_map(|(_, n)| n.label().map(|l| (l.to_owned(), n.toggled())))
            .collect()
    };
    let buttons: Vec<String> = labels_with(Role::Button).into_iter().map(|(l, _)| l).collect();
    assert!(buttons.contains(&"Refresh profiles".to_string()), "{buttons:?}");
    assert!(buttons.contains(&"Open Shell".to_string()), "{buttons:?}");
    // VoiceOver reads which segment is selected.
    let segments = labels_with(Role::RadioButton);
    assert!(segments.contains(&("Overview".to_string(), Some(Toggled::True))), "{segments:?}");
    assert!(segments.contains(&("Logs".to_string(), Some(Toggled::False))), "{segments:?}");
}

#[test]
fn filled_button_changes_fill_on_hover_and_shows_a_focus_ring() {
    use colima_ui::ui::components::primary_button;
    let palette = ColimaPalette::light();
    let ctx = egui::Context::default();
    ctx.set_fonts(colima_ui::core::theme::font_definitions());
    // Renders a few frames (egui styles a widget by its state in the previous frame) and returns
    // the button's rect and the rect shapes painted over it.
    let render = |events: Vec<egui::Event>| -> (egui::Rect, Vec<egui::epaint::RectShape>) {
        let mut button = egui::Rect::NOTHING;
        let mut shapes = Vec::new();
        for events in [events, Vec::new(), Vec::new()] {
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                button = primary_button(ui, &palette, "Start VM").rect;
            });
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        let rects = shapes
            .into_iter()
            .filter_map(|c| match c.shape {
                egui::Shape::Rect(r) if r.rect.intersects(button) => Some(r),
                _ => None,
            })
            .collect();
        (button, rects)
    };
    let fills = |rects: &[egui::epaint::RectShape]| -> Vec<egui::Color32> {
        rects.iter().map(|r| r.fill).filter(|f| *f != egui::Color32::TRANSPARENT).collect()
    };
    let is_focus_ring = |r: &egui::epaint::RectShape| r.stroke.width == 2.0 && r.stroke.color == palette.accent;

    let (button, idle) = render(Vec::new());
    assert_eq!(fills(&idle), vec![palette.accent_button], "idle fill");
    assert!(!idle.iter().any(is_focus_ring), "no focus ring before focus");

    let (_, hovered) = render(vec![egui::Event::PointerMoved(button.center())]);
    let hover_fills = fills(&hovered);
    assert_eq!(hover_fills.len(), 1, "{hover_fills:?}");
    assert_ne!(hover_fills[0], palette.accent_button, "hover must change the fill");

    let tab = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let (_, focused) = render(vec![egui::Event::PointerGone, tab]);
    assert!(focused.iter().any(is_focus_ring), "focused button must draw a focus ring");
}

#[test]
fn creating_profile_stays_selected_until_colima_lists_it() {
    let (mut app, _dir) = make_test_app(false);
    app.rt.block_on(app.profile_store.refresh(false));
    assert!(!app.profile_store.state().profiles.iter().any(|p| p.name == "new-vm"));
    // What "Create & Start" does on the UI thread; `colima start new-vm` then runs for minutes.
    let config = colima_ui::models::profile_create::ProfileCreateConfig {
        name: "new-vm".to_string(),
        ..Default::default()
    };
    app.profile_store.begin_create(&config);
    app.rt.block_on(app.profile_store.refresh(false)); // the 5s poll: `colima list` lacks new-vm
    let ctx = egui::Context::default();
    run_frame(&ctx, egui::vec2(1369.0, 1095.0), |ui| app.render_root_ui(ui));
    let selected = app.profile_store.state().sidebar_selection.clone();
    assert_eq!(
        selected.as_ref().map(|s| s.profile_name().to_string()).as_deref(),
        Some("new-vm"),
        "the profile being created must stay selected so its start log is visible"
    );
    assert!(app.profile_store.state().profiles.iter().any(|p| p.name == "new-vm"), "and listed in the sidebar");
}

#[test]
fn sidebar_selects_a_stopped_profile_without_starting_it_and_opens_logs() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let (app, _dir) = make_test_app(false);
    app.rt.block_on(app.profile_store.refresh(false));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1080.0, 680.0))
        .with_context_setup(|ctx| ctx.set_fonts(colima_ui::core::theme::font_definitions()))
        .build_ui_state(|ui, app| app.render_root_ui(ui), app);
    harness.run_steps(3);
    harness.get_by_label("Show work").click();
    harness.run_steps(3);
    {
        let state = harness.state().profile_store.state();
        assert_eq!(state.sidebar_selection, Some(SidebarSelection::Overview("work".into())));
        assert!(!state.is_in_flight("work"));
        assert!(state.profiles.iter().any(|p| p.name == "work" && p.status == ProfileStatus::Stopped));
    }
    harness.get_by_label("No recent output.");
    harness.get_by_label("View Logs").click();
    harness.run_steps(2);
    assert_eq!(harness.state().profile_store.state().selected_profile_tab, ProfileTab::Logs);
}
