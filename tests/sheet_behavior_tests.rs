mod common;

use std::sync::Arc;
use std::time::Duration;

use colima_ui::core::error::CommandError;
use colima_ui::models::container::RunContainerConfig;
use colima_ui::models::image::DockerImage;
use colima_ui::services::cli_container_engine::CLIContainerEngine;
use colima_ui::ui::app::ColimaUiApp;
use colima_ui::ui::sheets::{ActiveModal, NewProfileSheetState, RunContainerSheetState, TagImageSheetState};
use common::{make_test_app, MockBinaryLocator, MockRunner};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn harness(app: ColimaUiApp) -> Harness<'static, ColimaUiApp> {
    // Fonts must be registered a frame before the first one that uses the app's font families.
    let mut fonts_ready = false;
    let mut harness = Harness::builder().with_size(egui::vec2(1180.0, 760.0)).build_ui_state(
        move |ui, app: &mut ColimaUiApp| {
            if !fonts_ready {
                ui.ctx().set_fonts(colima_ui::core::theme::font_definitions());
                fonts_ready = true;
                return;
            }
            app.render_root_ui(ui)
        },
        app,
    );
    harness.run_steps(3);
    harness
}

/// Steps frames until `done` holds; the sheets finish their work on the app's tokio runtime.
fn step_until(harness: &mut Harness<'static, ColimaUiApp>, done: impl Fn(&Harness<'static, ColimaUiApp>) -> bool) {
    for _ in 0..200 {
        harness.step();
        if done(harness) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("condition not reached");
}

#[test]
fn create_and_start_with_an_untouched_name_says_the_name_is_empty() {
    let (mut app, _dir) = make_test_app(false);
    app.active_modal = Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
    let mut harness = harness(app);
    assert!(harness.query_by_label("Profile name cannot be empty.").is_none());

    harness.get_by_label("Create & Start").click();
    harness.run_steps(2);

    harness.get_by_label("Profile name cannot be empty.");
    assert!(matches!(harness.state().active_modal, Some(ActiveModal::NewProfile(_))));
}

#[test]
fn new_profile_sheet_opens_with_the_name_field_focused() {
    let (mut app, _dir) = make_test_app(false);
    app.active_modal = Some(ActiveModal::NewProfile(NewProfileSheetState::default()));
    let harness = harness(app);

    assert!(harness.get_by_label("Name *").is_focused());
}

#[test]
fn tab_stays_inside_the_open_sheet() {
    let (mut app, _dir) = make_test_app(false);
    app.active_modal = Some(ActiveModal::TagImage(TagImageSheetState {
        image: DockerImage::new("sha256:aaa111222333", "nginx", "latest", "42.6MB", "2 weeks ago"),
        target_reference: "myrepo/nginx:v1".into(),
        is_submitting: false,
    }));
    let mut harness = harness(app);

    for _ in 0..6 {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(2);
        let focused = harness
            .query_by(|node| node.is_focused())
            .and_then(|node| node.accesskit_node().label())
            .unwrap_or_default();
        assert!(
            ["TARGET (REPO[:TAG]) *", "Tag", "Cancel"].contains(&focused.as_str()),
            "Tab moved focus out of the sheet, to {focused:?}"
        );
    }
}

#[test]
fn failed_run_keeps_the_sheet_open_with_the_input_and_the_error() {
    let (mut app, _dir) = make_test_app(false);
    let runner = MockRunner::new();
    runner.set_run_handler(|inv| {
        if inv.arguments.iter().any(|a| a == "run") {
            return Err(CommandError::Failed {
                command: "docker run".into(),
                exit_code: 125,
                stderr: "port is already allocated".into(),
            });
        }
        Ok(String::new())
    });
    let engine = CLIContainerEngine::docker("colima", runner, MockBinaryLocator::default_live());
    app.image_store.configure(Some("default"), Some(Arc::new(engine)));
    app.active_modal = Some(ActiveModal::RunContainer(RunContainerSheetState {
        config: RunContainerConfig { image: "nginx:latest".into(), ..Default::default() },
        context_name: Some("colima".into()),
        is_submitting: false,
    }));
    let mut harness = harness(app);

    harness.get_by_label("Run").click();
    step_until(&mut harness, |h| h.query_by_label_contains("port is already allocated").is_some());

    let Some(ActiveModal::RunContainer(state)) = &harness.state().active_modal else {
        panic!("the Run Container sheet closed on failure");
    };
    assert_eq!(state.config.image, "nginx:latest");
    assert!(!state.is_submitting);
}

#[test]
fn successful_run_closes_the_sheet() {
    let (mut app, _dir) = make_test_app(false);
    let runner = MockRunner::new();
    let engine = CLIContainerEngine::docker("colima", runner, MockBinaryLocator::default_live());
    app.image_store.configure(Some("default"), Some(Arc::new(engine)));
    app.active_modal = Some(ActiveModal::RunContainer(RunContainerSheetState {
        config: RunContainerConfig { image: "nginx:latest".into(), ..Default::default() },
        context_name: Some("colima".into()),
        is_submitting: false,
    }));
    let mut harness = harness(app);

    harness.get_by_label("Run").click();
    step_until(&mut harness, |h| h.state().active_modal.is_none());
}
