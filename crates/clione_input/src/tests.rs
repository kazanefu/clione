use clione_core::{
    App, ButtonState, InputEvent, InputState, Key, KeyCode, KeyboardEvent, KeyboardModifiers,
    MouseButton, MouseEvent, MouseEventKind, Vec2i,
};

use crate::{InputPlugin, InputSettings, KeyCodeSupport, KeyboardInput, MouseInput};

#[test]
fn key_press() {
    let mut input = KeyboardInput::default();

    input.press_code(Some(KeyCode::KeyW));

    assert!(input.pressed(KeyCode::KeyW));
    assert!(input.just_pressed(KeyCode::KeyW));
    assert!(!input.just_released(KeyCode::KeyW));
}

#[test]
fn key_release() {
    let mut input = KeyboardInput::default();

    input.press_code(Some(KeyCode::KeyW));
    input.clear_frame();
    input.release_code(Some(KeyCode::KeyW));

    assert!(!input.pressed(KeyCode::KeyW));
    assert!(!input.just_pressed(KeyCode::KeyW));
    assert!(input.just_released(KeyCode::KeyW));
}

#[test]
fn repeated_press() {
    let mut input = KeyboardInput::default();

    input.press_code(Some(KeyCode::KeyW));
    input.press_code(Some(KeyCode::KeyW));

    assert!(input.just_pressed(KeyCode::KeyW));
}

#[test]
fn keyboard_input_plugin() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);

    app.world_mut()
        .send_message(InputEvent::Keyboard(clione_core::KeyboardEvent {
            key: clione_core::Key::Char('w'),
            key_code: Some(KeyCode::KeyW),
            modifiers: clione_core::KeyboardModifiers::default(),
            state: clione_core::ButtonState::Pressed,
        }));

    app.update();

    let input = app.world().resource::<KeyboardInput>().unwrap();

    assert_eq!(input.get(KeyCode::KeyW), InputState::JustPressed);
    assert!(input.pressed(KeyCode::KeyW));
    assert!(input.just_pressed(KeyCode::KeyW));
    assert!(input.just_pressed(Key::Char('w')));

    // Next frame: transient state is cleared.
    app.update();

    let input = app.world().resource::<KeyboardInput>().unwrap();

    assert_eq!(input.get(KeyCode::KeyW), InputState::Pressed);
    assert!(!input.just_pressed(KeyCode::KeyW));
    assert!(!input.just_pressed(Key::Char('w')));

    // Release the key.
    app.world_mut()
        .send_message(InputEvent::Keyboard(clione_core::KeyboardEvent {
            key: clione_core::Key::Char('w'),
            key_code: Some(KeyCode::KeyW),
            modifiers: clione_core::KeyboardModifiers::default(),
            state: clione_core::ButtonState::Released,
        }));

    app.update();

    let input = app.world().resource::<KeyboardInput>().unwrap();

    assert_eq!(input.get(KeyCode::KeyW), InputState::JustReleased);
    assert!(!input.pressed(KeyCode::KeyW));
}

#[test]
fn repeated_press_sets_just_pressed_again_without_a_release() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);

    for _ in 0..2 {
        app.world_mut()
            .send_message(InputEvent::Keyboard(clione_core::KeyboardEvent {
                key: Key::Char('w'),
                key_code: None,
                modifiers: clione_core::KeyboardModifiers::default(),
                state: clione_core::ButtonState::Pressed,
            }));
        app.update();
    }

    let input = app.world().resource::<KeyboardInput>().unwrap();
    assert!(input.pressed(Key::Char('w')));
    assert!(input.just_pressed(Key::Char('w')));
}

#[test]
fn quit_event_is_exposed_for_one_frame() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);
    app.world_mut().send_message(InputEvent::Quit);

    app.update();
    assert!(
        app.world()
            .resource::<KeyboardInput>()
            .unwrap()
            .quit_requested()
    );

    app.update();
    assert!(
        !app.world()
            .resource::<KeyboardInput>()
            .unwrap()
            .quit_requested()
    );
}

#[test]
fn text_input_plugin() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);

    app.world_mut()
        .send_message(InputEvent::Text("Hello".to_string()));

    app.update();

    let input = app.world().resource::<crate::text::TextInput>().unwrap();

    assert_eq!(input.just_received(), Some("Hello"));
    assert_eq!(input.received(), "Hello");

    // Next frame: transient state is cleared.
    app.update();

    let input = app.world().resource::<crate::text::TextInput>().unwrap();

    assert_eq!(input.just_received(), None);
    assert_eq!(input.received(), "Hello");
}

#[test]
fn get_input_settings() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);

    let settings = app
        .world()
        .resource::<crate::settings::InputSettings>()
        .unwrap();

    assert_eq!(
        settings.capabilities.key_code,
        crate::settings::KeyCodeSupport::Unknown
    );
    assert_eq!(settings.mode, crate::settings::InputMode::Raw,)
}

fn game_app() -> App {
    let mut app = App::new();
    app.add_plugins(InputPlugin);
    let mut settings = InputSettings::game();
    settings.capabilities.key_release = KeyCodeSupport::Supported;
    app.insert_resource(settings);
    app
}

fn key(character: char, state: ButtonState) -> InputEvent {
    InputEvent::Keyboard(KeyboardEvent {
        key: Key::Char(character),
        key_code: None,
        modifiers: KeyboardModifiers::default(),
        state,
    })
}

fn mouse(x: i32, y: i32, kind: MouseEventKind) -> InputEvent {
    InputEvent::Mouse(MouseEvent {
        position: Vec2i::new(x, y),
        kind,
        modifiers: KeyboardModifiers::default(),
    })
}

fn tick(app: &mut App, events: impl IntoIterator<Item = InputEvent>) {
    for event in events {
        app.world_mut().send_message(event);
    }
    app.update();
}

fn keyboard(app: &App) -> &KeyboardInput {
    app.world().resource().unwrap()
}

#[test]
fn tap_within_one_tick_is_not_lost() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);
    tick(
        &mut app,
        [
            key('w', ButtonState::Pressed),
            key('w', ButtonState::Released),
        ],
    );
    let input = keyboard(&app);
    assert!(input.just_pressed(Key::Char('w')) && input.just_released(Key::Char('w')));
    assert!(!input.pressed(Key::Char('w')));
}

#[test]
fn release_with_changed_shift_state_releases_the_key() {
    let mut app = App::new();
    app.add_plugins(InputPlugin);
    tick(&mut app, [key('w', ButtonState::Pressed)]);
    tick(&mut app, [key('W', ButtonState::Released)]);
    assert!(!keyboard(&app).pressed(Key::Char('w')));
    assert!(keyboard(&app).just_released(Key::Char('w')));
}

#[test]
fn game_settings_ignore_case_and_repeat() {
    let mut app = game_app();
    tick(&mut app, [key('W', ButtonState::Pressed)]);
    assert!(keyboard(&app).just_pressed(Key::Char('w')));
    assert!(keyboard(&app).just_pressed(Key::Char('W')));

    tick(&mut app, [key('w', ButtonState::Pressed)]);
    assert_eq!(keyboard(&app).get(Key::Char('w')), InputState::Pressed);

    tick(&mut app, [key('w', ButtonState::Released)]);
    tick(&mut app, [key('w', ButtonState::Pressed)]);
    assert!(keyboard(&app).just_pressed(Key::Char('w')));
}

#[test]
fn repeat_is_kept_while_releases_are_not_reported() {
    let mut app = game_app();
    app.insert_resource(InputSettings::game());
    tick(&mut app, [key('w', ButtonState::Pressed)]);
    tick(&mut app, [key('w', ButtonState::Pressed)]);
    assert!(keyboard(&app).just_pressed(Key::Char('w')));
}

#[test]
fn losing_focus_releases_keys_and_buttons() {
    let mut app = game_app();
    tick(
        &mut app,
        [
            key('w', ButtonState::Pressed),
            mouse(0, 0, MouseEventKind::Pressed(MouseButton::Left)),
        ],
    );
    tick(&mut app, [InputEvent::FocusLost]);
    assert_eq!(keyboard(&app).get(Key::Char('w')), InputState::JustReleased);
    let mouse = app.world().resource::<MouseInput>().unwrap();
    assert_eq!(mouse.get(MouseButton::Left), InputState::JustReleased);
}

#[test]
fn mouse_state_follows_events() {
    let mut app = game_app();
    assert_eq!(
        app.world().resource::<MouseInput>().unwrap().position(),
        None
    );
    tick(
        &mut app,
        [
            mouse(3, 4, MouseEventKind::Moved),
            mouse(5, 6, MouseEventKind::Pressed(MouseButton::Right)),
            mouse(5, 6, MouseEventKind::Scrolled(Vec2i::new(0, 1))),
            mouse(5, 6, MouseEventKind::Scrolled(Vec2i::new(0, 1))),
        ],
    );
    let input = app.world().resource::<MouseInput>().unwrap();
    assert_eq!(input.position(), Some(Vec2i::new(5, 6)));
    assert_eq!(input.scroll(), Vec2i::new(0, 2));
    assert!(input.just_moved() && input.just_pressed(MouseButton::Right));
    assert!(!input.pressed(MouseButton::Left));

    tick(&mut app, []);
    let input = app.world().resource::<MouseInput>().unwrap();
    assert_eq!(input.scroll(), Vec2i::default());
    assert_eq!(input.get(MouseButton::Right), InputState::Pressed);
    assert!(!input.just_moved());
}
