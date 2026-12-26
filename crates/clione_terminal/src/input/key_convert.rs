use clione_core::{
    ButtonState, InputEvent, Key, KeyCode, KeyboardEvent, KeyboardModifiers, MouseButton,
    MouseEvent, MouseEventKind, Vec2i,
};
use crossterm::event::{
    Event, KeyCode as CrosstermKeyCode, KeyEvent as CrosstermKeyEvent, KeyEventKind, KeyEventState,
    KeyModifiers as CrosstermModifiers, MouseButton as CrosstermMouseButton,
    MouseEvent as CrosstermMouseEvent, MouseEventKind as CrosstermMouseEventKind,
};

pub(crate) fn convert_key_event(event: CrosstermKeyEvent) -> Option<InputEvent> {
    let (key, key_code) = convert_key(event.code)?;
    let state = match event.kind {
        KeyEventKind::Release => ButtonState::Released,
        KeyEventKind::Press | KeyEventKind::Repeat => ButtonState::Pressed,
    };

    let mut modifiers = convert_modifiers(event.modifiers);
    if event.state.contains(KeyEventState::CAPS_LOCK) {
        modifiers |= KeyboardModifiers::CAPS_LOCK;
    }
    if event.state.contains(KeyEventState::NUM_LOCK) {
        modifiers |= KeyboardModifiers::NUM_LOCK;
    }
    if event.state.contains(KeyEventState::KEYPAD) {
        modifiers |= KeyboardModifiers::KEYPAD;
    }

    Some(InputEvent::Keyboard(KeyboardEvent {
        key,
        key_code,
        modifiers,
        state,
    }))
}

fn convert_modifiers(terminal_modifiers: CrosstermModifiers) -> KeyboardModifiers {
    let mut modifiers = KeyboardModifiers::default();
    for (terminal, clione) in [
        (CrosstermModifiers::SHIFT, KeyboardModifiers::SHIFT),
        (CrosstermModifiers::CONTROL, KeyboardModifiers::CONTROL),
        (CrosstermModifiers::ALT, KeyboardModifiers::ALT),
        (CrosstermModifiers::SUPER, KeyboardModifiers::SUPER),
        (CrosstermModifiers::HYPER, KeyboardModifiers::HYPER),
        (CrosstermModifiers::META, KeyboardModifiers::META),
    ] {
        if terminal_modifiers.contains(terminal) {
            modifiers |= clione;
        }
    }
    modifiers
}

fn convert_mouse_event(event: CrosstermMouseEvent) -> MouseEvent {
    let button = |button| match button {
        CrosstermMouseButton::Left => MouseButton::Left,
        CrosstermMouseButton::Right => MouseButton::Right,
        CrosstermMouseButton::Middle => MouseButton::Middle,
    };
    let kind = match event.kind {
        CrosstermMouseEventKind::Down(pressed) => MouseEventKind::Pressed(button(pressed)),
        CrosstermMouseEventKind::Up(released) => MouseEventKind::Released(button(released)),
        CrosstermMouseEventKind::Moved | CrosstermMouseEventKind::Drag(_) => MouseEventKind::Moved,
        CrosstermMouseEventKind::ScrollUp => MouseEventKind::Scrolled(Vec2i::new(0, -1)),
        CrosstermMouseEventKind::ScrollDown => MouseEventKind::Scrolled(Vec2i::new(0, 1)),
        CrosstermMouseEventKind::ScrollLeft => MouseEventKind::Scrolled(Vec2i::new(-1, 0)),
        CrosstermMouseEventKind::ScrollRight => MouseEventKind::Scrolled(Vec2i::new(1, 0)),
    };
    MouseEvent {
        position: Vec2i::new(i32::from(event.column), i32::from(event.row)),
        kind,
        modifiers: convert_modifiers(event.modifiers),
    }
}

/// Appends the Clione events for one crossterm event.
///
/// A typed character produces a key event and a text event. Ctrl-C produces a key
/// event and [`InputEvent::Quit`]. Consecutive mouse movements are merged.
pub(crate) fn convert_event(event: Event, buffer: &mut Vec<InputEvent>) {
    match event {
        Event::Key(key_event) => {
            let is_text = matches!(key_event.code, CrosstermKeyCode::Char(_))
                && !key_event
                    .modifiers
                    .intersects(CrosstermModifiers::CONTROL | CrosstermModifiers::ALT)
                && key_event.kind != KeyEventKind::Release;
            let is_interrupt = matches!(key_event.code, CrosstermKeyCode::Char('c' | 'C'))
                && key_event.modifiers.contains(CrosstermModifiers::CONTROL)
                && key_event.kind != KeyEventKind::Release;
            let text = if let CrosstermKeyCode::Char(character) = key_event.code {
                Some(character)
            } else {
                None
            };
            buffer.extend(convert_key_event(key_event));
            if is_text && let Some(character) = text {
                buffer.push(InputEvent::Text(character.to_string()));
            }
            if is_interrupt {
                buffer.push(InputEvent::Quit);
            }
        }
        Event::Paste(text) => {
            buffer.push(InputEvent::Text(text));
        }
        Event::Resize(width, height) => {
            buffer.push(InputEvent::Resize(clione_core::Size::new(width, height)));
        }
        Event::Mouse(mouse_event) => {
            let mouse = convert_mouse_event(mouse_event);
            match buffer.last_mut() {
                Some(InputEvent::Mouse(last))
                    if last.kind == MouseEventKind::Moved
                        && mouse.kind == MouseEventKind::Moved =>
                {
                    *last = mouse;
                }
                _ => buffer.push(InputEvent::Mouse(mouse)),
            }
        }
        Event::FocusGained => buffer.push(InputEvent::FocusGained),
        Event::FocusLost => buffer.push(InputEvent::FocusLost),
    }
}

/// Maps a key. Characters have no key code because crossterm does not report it.
fn convert_key(code: CrosstermKeyCode) -> Option<(Key, Option<KeyCode>)> {
    let pair = match code {
        CrosstermKeyCode::Char(character) => (Key::Char(character), None),
        CrosstermKeyCode::Esc => (Key::Escape, Some(KeyCode::Escape)),
        CrosstermKeyCode::Enter => (Key::Enter, Some(KeyCode::Enter)),
        CrosstermKeyCode::Backspace => (Key::Backspace, Some(KeyCode::Backspace)),
        CrosstermKeyCode::Up => (Key::Up, Some(KeyCode::ArrowUp)),
        CrosstermKeyCode::Down => (Key::Down, Some(KeyCode::ArrowDown)),
        CrosstermKeyCode::Left => (Key::Left, Some(KeyCode::ArrowLeft)),
        CrosstermKeyCode::Right => (Key::Right, Some(KeyCode::ArrowRight)),
        CrosstermKeyCode::Home => (Key::Code(KeyCode::Home), Some(KeyCode::Home)),
        CrosstermKeyCode::End => (Key::Code(KeyCode::End), Some(KeyCode::End)),
        CrosstermKeyCode::PageUp => (Key::Code(KeyCode::PageUp), Some(KeyCode::PageUp)),
        CrosstermKeyCode::PageDown => (Key::Code(KeyCode::PageDown), Some(KeyCode::PageDown)),
        CrosstermKeyCode::Tab | CrosstermKeyCode::BackTab => {
            (Key::Code(KeyCode::Tab), Some(KeyCode::Tab))
        }
        CrosstermKeyCode::Delete => (Key::Code(KeyCode::Delete), Some(KeyCode::Delete)),
        CrosstermKeyCode::Insert => (Key::Code(KeyCode::Insert), Some(KeyCode::Insert)),
        CrosstermKeyCode::F(number) => {
            let code = function_key(number)?;
            (Key::Code(code), Some(code))
        }
        CrosstermKeyCode::CapsLock => (Key::Code(KeyCode::CapsLock), Some(KeyCode::CapsLock)),
        CrosstermKeyCode::ScrollLock => (Key::Code(KeyCode::ScrollLock), Some(KeyCode::ScrollLock)),
        CrosstermKeyCode::NumLock => (Key::Code(KeyCode::NumLock), Some(KeyCode::NumLock)),
        CrosstermKeyCode::PrintScreen => {
            (Key::Code(KeyCode::PrintScreen), Some(KeyCode::PrintScreen))
        }
        CrosstermKeyCode::Pause => (Key::Code(KeyCode::Pause), Some(KeyCode::Pause)),
        CrosstermKeyCode::Menu => (Key::Code(KeyCode::ContextMenu), Some(KeyCode::ContextMenu)),
        CrosstermKeyCode::KeypadBegin => (Key::Code(KeyCode::Numpad5), Some(KeyCode::Numpad5)),
        _ => return None,
    };
    Some(pair)
}

fn function_key(number: u8) -> Option<KeyCode> {
    Some(match number {
        1 => KeyCode::F1,
        2 => KeyCode::F2,
        3 => KeyCode::F3,
        4 => KeyCode::F4,
        5 => KeyCode::F5,
        6 => KeyCode::F6,
        7 => KeyCode::F7,
        8 => KeyCode::F8,
        9 => KeyCode::F9,
        10 => KeyCode::F10,
        11 => KeyCode::F11,
        12 => KeyCode::F12,
        13 => KeyCode::F13,
        14 => KeyCode::F14,
        15 => KeyCode::F15,
        16 => KeyCode::F16,
        17 => KeyCode::F17,
        18 => KeyCode::F18,
        19 => KeyCode::F19,
        20 => KeyCode::F20,
        21 => KeyCode::F21,
        22 => KeyCode::F22,
        23 => KeyCode::F23,
        24 => KeyCode::F24,
        25 => KeyCode::F25,
        26 => KeyCode::F26,
        27 => KeyCode::F27,
        28 => KeyCode::F28,
        29 => KeyCode::F29,
        30 => KeyCode::F30,
        31 => KeyCode::F31,
        32 => KeyCode::F32,
        33 => KeyCode::F33,
        34 => KeyCode::F34,
        35 => KeyCode::F35,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEvent, KeyModifiers};

    #[test]
    fn converts_modified_char_without_treating_it_as_text() {
        let event = Event::Key(KeyEvent::new(
            CrosstermKeyCode::Char('x'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        let mut buffer = Vec::new();
        convert_event(event, &mut buffer);
        assert!(matches!(
            &buffer.as_slice(),
            [InputEvent::Keyboard(KeyboardEvent {
                key: Key::Char('x'),
                modifiers,
                state: ButtonState::Pressed,
                ..
            })] if modifiers.contains(KeyboardModifiers::CONTROL)
                && modifiers.contains(KeyboardModifiers::SHIFT)
        ));
    }

    #[test]
    fn emits_text_and_quit_for_plain_char_and_control_c() {
        let mut buffer = Vec::new();
        convert_event(
            Event::Key(CrosstermKeyEvent::new(
                CrosstermKeyCode::Char('x'),
                KeyModifiers::empty(),
            )),
            &mut buffer,
        );
        assert_eq!(
            buffer,
            vec![
                InputEvent::Keyboard(KeyboardEvent {
                    key: Key::Char('x'),
                    key_code: None,
                    modifiers: KeyboardModifiers::default(),
                    state: ButtonState::Pressed,
                }),
                InputEvent::Text("x".into()),
            ]
        );

        convert_event(
            Event::Key(CrosstermKeyEvent::new(
                CrosstermKeyCode::Char('c'),
                KeyModifiers::CONTROL,
            )),
            &mut buffer,
        );
        assert_eq!(buffer.last(), Some(&InputEvent::Quit));
        convert_event(
            Event::Key(CrosstermKeyEvent::new(
                CrosstermKeyCode::Char('C'),
                KeyModifiers::CONTROL,
            )),
            &mut buffer,
        );
        assert_eq!(buffer.last(), Some(&InputEvent::Quit));
    }

    #[test]
    fn maps_release_and_resize_events() {
        let mut key = CrosstermKeyEvent::new_with_kind(
            CrosstermKeyCode::Left,
            KeyModifiers::empty(),
            KeyEventKind::Release,
        );
        key.state = KeyEventState::CAPS_LOCK | KeyEventState::KEYPAD;
        assert!(matches!(
            convert_key_event(key),
            Some(InputEvent::Keyboard(KeyboardEvent {
                key: Key::Left,
                state: ButtonState::Released,
                modifiers,
                ..
            })) if modifiers.contains(KeyboardModifiers::CAPS_LOCK)
                && modifiers.contains(KeyboardModifiers::KEYPAD)
        ));
        let mut buffer = Vec::new();
        convert_event(Event::Resize(120, 40), &mut buffer);

        assert_eq!(
            buffer,
            vec![InputEvent::Resize(clione_core::Size::new(120, 40))]
        );
    }

    #[test]
    fn converts_mouse_events_and_merges_movements() {
        let mouse = |column, row, kind| {
            Event::Mouse(CrosstermMouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::SHIFT,
            })
        };
        let mut buffer = Vec::new();
        for event in [
            mouse(1, 1, CrosstermMouseEventKind::Moved),
            mouse(
                2,
                3,
                CrosstermMouseEventKind::Drag(CrosstermMouseButton::Left),
            ),
            mouse(
                2,
                3,
                CrosstermMouseEventKind::Up(CrosstermMouseButton::Left),
            ),
            mouse(2, 3, CrosstermMouseEventKind::ScrollUp),
            Event::FocusLost,
        ] {
            convert_event(event, &mut buffer);
        }
        let expected = |kind| {
            InputEvent::Mouse(MouseEvent {
                position: Vec2i::new(2, 3),
                kind,
                modifiers: KeyboardModifiers::SHIFT,
            })
        };
        assert_eq!(
            buffer,
            vec![
                expected(MouseEventKind::Moved),
                expected(MouseEventKind::Released(MouseButton::Left)),
                expected(MouseEventKind::Scrolled(Vec2i::new(0, -1))),
                InputEvent::FocusLost,
            ]
        );
    }
}
