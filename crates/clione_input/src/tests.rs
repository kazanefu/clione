use clione_core::{App, InputEvent, InputState, Key, KeyCode};

use crate::{InputPlugin, KeyboardInput};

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
