//! Key bindings and text input.

use clione::prelude::*;

use super::{
    commands::{clear_commands, execute_command, redo, request_quit, save, undo},
    state::{EditorState, Mode},
};

pub(super) fn handle_editor_input(context: &mut SystemContext) {
    let Some(mut reader) = context.message_reader::<InputEvent>() else {
        return;
    };
    let Some(state) = context.resource_mut::<EditorState>() else {
        return;
    };
    let mut should_exit = false;
    for event in reader.read() {
        match event {
            InputEvent::Keyboard(keyboard) if keyboard.state == ButtonState::Pressed => {
                should_exit |=
                    handle_key(state, keyboard.key, keyboard.key_code, keyboard.modifiers);
            }
            InputEvent::Text(text) => handle_text(state, text),
            InputEvent::Quit => should_exit |= request_quit(state),
            InputEvent::Resize(_) | InputEvent::Keyboard(_) => {}
        }
    }
    if should_exit {
        context
            .resource_mut::<AppExit>()
            .expect("App installs AppExit")
            .request();
    }
}

/// Handles a key press, returning whether the editor should exit.
pub(super) fn handle_key(
    state: &mut EditorState,
    key: Key,
    key_code: Option<KeyCode>,
    modifiers: KeyboardModifiers,
) -> bool {
    if modifiers.contains(KeyboardModifiers::CONTROL) {
        let camera_delta = match key {
            Key::Left => Some((-1, 0)),
            Key::Right => Some((1, 0)),
            Key::Up => Some((0, -1)),
            Key::Down => Some((0, 1)),
            _ => None,
        };
        if let Some((delta_x, delta_y)) = camera_delta {
            state.pan_camera(delta_x, delta_y);
            return false;
        }
        let control_key = match key {
            Key::Char(character) => Some(character.to_ascii_lowercase()),
            _ => None,
        };
        match control_key {
            Some('s') => save(state),
            Some('q') => return request_quit(state),
            Some('z') => undo(state),
            Some('y') => redo(state),
            Some('l') => clear_commands(state),
            Some('h') => {
                state.show_help = !state.show_help;
                state.ui_dirty = true;
            }
            Some('p') => {
                if state.mode != Mode::Command {
                    state.previous_mode = state.mode;
                    state.mode = Mode::Command;
                    state.command.clear();
                    state.status.clear();
                    state.ui_dirty = true;
                }
            }
            Some('m') => {
                state.mode = match state.mode {
                    Mode::Text => Mode::Foreground,
                    Mode::Foreground => Mode::Background,
                    Mode::Background | Mode::Command => Mode::Text,
                };
                state.ui_dirty = true;
            }
            _ => {}
        }
        return false;
    }

    if key == Key::Escape || key_code == Some(KeyCode::Escape) {
        if state.mode == Mode::Command {
            state.mode = state.previous_mode;
            state.command.clear();
            state.status = "Command cancelled".to_owned();
            state.ui_dirty = true;
        }
        return false;
    }

    if key_code == Some(KeyCode::F1) || key == Key::Code(KeyCode::F1) {
        state.show_help = !state.show_help;
        state.ui_dirty = true;
        return false;
    }

    if state.mode == Mode::Command {
        match key {
            Key::Enter => return execute_command(state),
            Key::Backspace => {
                state.command.pop();
                state.ui_dirty = true;
            }
            _ if key_code == Some(KeyCode::Backspace) => {
                state.command.pop();
                state.ui_dirty = true;
            }
            _ => {}
        }
        return false;
    }

    match key {
        Key::Up | Key::Down | Key::Left | Key::Right => state.move_cursor(key),
        Key::Enter => {
            if state.cursor_y + 1 < state.size().height {
                state.cursor_y += 1;
                state.cursor_x = 0;
                state.ensure_cursor_visible();
                state.ui_dirty = true;
            }
        }
        Key::Backspace | Key::Code(KeyCode::Delete) if state.mode == Mode::Text => {
            if key == Key::Backspace {
                if state.cursor_x > 0 {
                    state.cursor_x -= 1;
                } else if state.cursor_y > 0 {
                    state.cursor_y -= 1;
                    state.cursor_x = state.size().width - 1;
                }
                state.ensure_cursor_visible();
            }
            state.set_glyph(None);
            state.ui_dirty = true;
        }
        _ if key_code == Some(KeyCode::Delete) && state.mode == Mode::Text => {
            state.set_glyph(None);
        }
        _ => {}
    }
    false
}

/// Handles typed or pasted text according to the current mode.
pub(super) fn handle_text(state: &mut EditorState, text: &str) {
    if state.mode == Mode::Command {
        state.command.push_str(text);
        state.ui_dirty = true;
        return;
    }

    match state.mode {
        Mode::Text => {
            for character in text.chars().filter(|character| !character.is_control()) {
                state.set_glyph(Some(character));
                state.advance_after_glyph();
            }
        }
        Mode::Foreground | Mode::Background if text.chars().count() == 1 => {
            match text.chars().next().unwrap() {
                'd' | 'D' => state.set_color(state.mode == Mode::Foreground, Color::Default),
                't' | 'T' => state.set_color(state.mode == Mode::Foreground, Color::Transparent),
                '[' | ']' => {
                    let cell = state.current_cell();
                    let foreground = state.mode == Mode::Foreground;
                    let current = if foreground {
                        cell.foreground
                    } else {
                        cell.background
                    };
                    let current = match current {
                        Color::Indexed(index) => index,
                        _ if text == "[" => 1,
                        _ => 0,
                    };
                    let next = if text == "[" {
                        current.saturating_sub(1)
                    } else {
                        current.saturating_add(1)
                    };
                    state.set_color(foreground, Color::Indexed(next));
                }
                _ => {}
            }
        }
        Mode::Foreground | Mode::Background => {}
        Mode::Command => unreachable!(),
    }
}
