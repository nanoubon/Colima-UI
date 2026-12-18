mod common;

use colima_ui::ui::app::ColimaUiApp;
use colima_ui::ui::sheets::{ActiveModal, NewProfileSheetState};
use common::make_test_app;
use eframe::App;
use egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn main_window(app: ColimaUiApp) -> Harness<'static, ColimaUiApp> {
    let mut frame = eframe::Frame::_new_kittest();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1080.0, 680.0))
        .with_context_setup(|ctx| ctx.set_fonts(colima_ui::core::theme::font_definitions()))
        .build_ui_state(
            move |ui, app: &mut ColimaUiApp| {
                app.logic(ui.ctx(), &mut frame);
                app.ui(ui, &mut frame);
            },
            app,
        );
    harness.run_steps(3);
    harness
}

fn click_red_button(harness: &mut Harness<'_, ColimaUiApp>) {
    harness
        .input_mut()
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .events
        .push(ViewportEvent::Close);
    harness.step();
}

#[test]
fn red_button_allows_native_exit_without_hiding_or_asking_again() {
    let (app, _dir) = make_test_app(false);
    app.rt.block_on(app.profile_store.refresh(false));
    let mut harness = main_window(app);
    click_red_button(&mut harness);

    let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
    assert!(!commands.contains(&ViewportCommand::CancelClose));
    assert!(!commands.contains(&ViewportCommand::Visible(false)));
    assert!(!commands.contains(&ViewportCommand::Close));
    assert!(harness.state().confirm_quit);
    assert!(harness.state().active_modal.is_none());
}

#[test]
fn canceling_quit_preserves_an_open_form_even_after_repeated_close_requests() {
    let (mut app, _dir) = make_test_app(false);
    let mut form = NewProfileSheetState::default();
    form.config.name = "unsaved-name".into();
    app.active_modal = Some(ActiveModal::NewProfile(form));
    app.profile_store
        .state()
        .in_flight_profiles
        .insert("default".into());
    let mut harness = main_window(app);

    for _ in 0..2 {
        click_red_button(&mut harness);
        let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
        assert!(commands.contains(&ViewportCommand::CancelClose));
        assert!(!commands.contains(&ViewportCommand::Visible(false)));
        assert!(!harness.state().confirm_quit);
    }
    harness.run_steps(2);
    harness.get_by_label("Keep Open").click();
    harness.run_steps(2);
    assert!(matches!(
        &harness.state().active_modal,
        Some(ActiveModal::NewProfile(state)) if state.config.name == "unsaved-name"
    ));
    assert!(!harness.state().confirm_quit);
}

#[test]
fn quit_anyway_allows_the_follow_up_close_while_still_busy() {
    let (app, _dir) = make_test_app(false);
    app.image_store.state().is_pulling = true;
    let mut harness = main_window(app);
    click_red_button(&mut harness);
    harness.run_steps(2);
    harness.get_by_label("Quit Anyway").click();
    harness.step();
    let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
    assert!(commands.contains(&ViewportCommand::Close));
    assert!(harness.state().confirm_quit);
    click_red_button(&mut harness);
    let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
    assert!(!commands.contains(&ViewportCommand::CancelClose));
}

#[test]
fn command_q_requests_application_exit() {
    let (app, _dir) = make_test_app(false);
    let mut harness = main_window(app);
    // The modifier may already be up by the time the next frame is painted.
    let events = &mut harness.input_mut().events;
    events.push(egui::Event::ModifiersChanged(Modifiers::COMMAND));
    events.push(egui::Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    });
    events.push(egui::Event::ModifiersChanged(Modifiers::NONE));
    harness.step();
    let commands = &harness.output().viewport_output[&ViewportId::ROOT].commands;
    assert!(commands.contains(&ViewportCommand::Close));
}

#[test]
fn popover_quit_targets_the_main_window_even_when_confirmation_is_needed() {
    for busy in [false, true] {
        let (mut app, _dir) = make_test_app(false);
        app.show_popover = true;
        if busy {
            app.profile_store
                .state()
                .in_flight_popover_containers
                .insert("work:web".into());
        }
        let mut harness = Harness::builder()
            .with_size(egui::vec2(360.0, 600.0))
            .with_context_setup(|ctx| ctx.set_fonts(colima_ui::core::theme::font_definitions()))
            .build_ui_state(|ui, app| app.render_popover_ui(ui), app);
        let popover = ViewportId::from_hash_of("colima_menubar_popover");
        harness.input_mut().viewport_id = popover;
        let info = harness.input_mut().viewports.entry(popover).or_default();
        info.parent = Some(ViewportId::ROOT);
        harness.run_steps(3);
        harness.get_by_label("Quit").click();
        harness.step();

        let output = &harness.output().viewport_output;
        let root = &output[&ViewportId::ROOT].commands;
        assert!(!harness.state().show_popover);
        assert!(!output[&popover].commands.contains(&ViewportCommand::Close));
        if busy {
            assert!(root.contains(&ViewportCommand::Focus));
            assert!(!root.contains(&ViewportCommand::Close));
            assert!(matches!(
                harness.state().active_modal,
                Some(ActiveModal::QuitGuard)
            ));
        } else {
            assert!(root.contains(&ViewportCommand::Close));
        }
    }
}
