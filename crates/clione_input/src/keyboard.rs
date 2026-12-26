use std::collections::HashSet;

use clione_core::{ButtonState, InputEvent, InputState, Key, KeyCode};

use crate::{InputSettings, KeyCodeSupport};

/// A resource with the state of all keys in the current tick.
///
/// Keys can be looked up by [`Key`] or by [`KeyCode`]. A key that is pressed and
/// released within one tick is both just pressed and just released.
///
/// By default, key repeat counts as a new press, and `Key::Char('a')` and
/// `Key::Char('A')` are different keys. Games usually want neither, see
/// [`InputSettings::ignore_key_repeat`](crate::InputSettings::ignore_key_repeat) and
/// [`InputSettings::ignore_letter_case`](crate::InputSettings::ignore_letter_case).
///
/// All keys are released when the terminal loses the keyboard focus.
///
/// Not every terminal reports key releases. Without them, a key stays
/// [`pressed`](Self::pressed) after its first press, so check
/// [`TerminalCapabilities::key_release`](crate::TerminalCapabilities::key_release)
/// or use [`just_pressed`](Self::just_pressed).
#[derive(Debug, Default)]
pub struct KeyboardInput {
    /// Key codes that are currently held.
    pressed_codes: HashSet<KeyCode>,
    /// Key codes that were pressed this tick.
    just_pressed_codes: HashSet<KeyCode>,
    /// Key codes that were released this tick.
    just_released_codes: HashSet<KeyCode>,
    /// Keys that are currently held.
    pressed: HashSet<Key>,
    /// Keys that were pressed this tick.
    just_pressed: HashSet<Key>,
    /// Keys that were released this tick.
    just_released: HashSet<Key>,
    quit_requested: bool,
    ignore_repeat: bool,
    ignore_letter_case: bool,
}

/// Returns the lowercase form of a letter, and other keys unchanged.
fn lowercase(key: Key) -> Key {
    match key {
        Key::Char(character) => Key::Char(single(character.to_lowercase(), character)),
        key => key,
    }
}

fn uppercase(key: Key) -> Key {
    match key {
        Key::Char(character) => Key::Char(single(character.to_uppercase(), character)),
        key => key,
    }
}

/// Returns the only item, or `original` if the conversion yields several characters.
fn single(mut converted: impl Iterator<Item = char>, original: char) -> char {
    match (converted.next(), converted.next()) {
        (Some(character), None) => character,
        _ => original,
    }
}

/// A value that identifies a key in [`KeyboardInput`]: a [`Key`] or a [`KeyCode`].
pub trait KeyIdentifier {
    /// Returns whether the key is currently held.
    fn pressed(&self, keyboard_input: &KeyboardInput) -> bool;
    /// Returns whether the key was pressed this tick.
    fn just_pressed(&self, keyboard_input: &KeyboardInput) -> bool;
    /// Returns whether the key was released this tick.
    fn just_released(&self, keyboard_input: &KeyboardInput) -> bool;
    /// Returns the state of the key.
    ///
    /// A press or release in the current tick takes precedence over
    /// [`InputState::Pressed`] and [`InputState::Released`].
    fn state(&self, input: &KeyboardInput) -> InputState {
        if self.just_pressed(input) {
            InputState::JustPressed
        } else if self.just_released(input) {
            InputState::JustReleased
        } else if self.pressed(input) {
            InputState::Pressed
        } else {
            InputState::Released
        }
    }
}

impl KeyIdentifier for KeyCode {
    fn pressed(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input.pressed_codes.contains(self)
    }
    fn just_pressed(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input.just_pressed_codes.contains(self)
    }
    fn just_released(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input.just_released_codes.contains(self)
    }
}

impl KeyIdentifier for Key {
    fn pressed(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input
            .pressed
            .contains(&keyboard_input.normalize(*self))
    }
    fn just_pressed(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input
            .just_pressed
            .contains(&keyboard_input.normalize(*self))
    }
    fn just_released(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input
            .just_released
            .contains(&keyboard_input.normalize(*self))
    }
}

impl KeyboardInput {
    /// Returns the state of a key.
    pub fn get<T: KeyIdentifier>(&self, key: T) -> InputState {
        key.state(self)
    }
    /// Returns whether a key is currently held, including the tick of the press.
    pub fn pressed<T: KeyIdentifier>(&self, key: T) -> bool {
        key.pressed(self)
    }
    /// Returns whether a key was pressed this tick.
    pub fn just_pressed<T: KeyIdentifier>(&self, key: T) -> bool {
        key.just_pressed(self)
    }
    /// Returns whether a key was released this tick.
    pub fn just_released<T: KeyIdentifier>(&self, key: T) -> bool {
        key.just_released(self)
    }
    /// Returns whether the input source requested termination this tick, for
    /// example because of Ctrl-C.
    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// Applies the settings that affect how events are interpreted.
    pub(crate) fn configure(&mut self, settings: &InputSettings) {
        // Without release events, a repeat cannot be told from a new press.
        self.ignore_repeat = settings.ignore_key_repeat
            && settings.capabilities.key_release == KeyCodeSupport::Supported;
        self.ignore_letter_case = settings.ignore_letter_case;
    }

    fn normalize(&self, key: Key) -> Key {
        if self.ignore_letter_case {
            lowercase(key)
        } else {
            key
        }
    }

    pub(crate) fn press_code(&mut self, key: Option<KeyCode>) {
        if let Some(key) = key
            && (self.pressed_codes.insert(key) || !self.ignore_repeat)
        {
            self.just_pressed_codes.insert(key);
        }
    }

    pub(crate) fn release_code(&mut self, key: Option<KeyCode>) {
        if let Some(key) = key
            && self.pressed_codes.remove(&key)
        {
            self.just_released_codes.insert(key);
        }
    }

    pub(crate) fn press(&mut self, key: Key) {
        let key = self.normalize(key);
        if self.pressed.insert(key) || !self.ignore_repeat {
            self.just_pressed.insert(key);
        }
    }

    pub(crate) fn release(&mut self, key: Key) {
        // Shift or Caps Lock may have changed since the key was pressed.
        for key in [key, lowercase(key), uppercase(key)] {
            if self.pressed.remove(&key) {
                self.just_released.insert(key);
            }
        }
    }

    fn release_all(&mut self) {
        self.just_released.extend(self.pressed.drain());
        self.just_released_codes.extend(self.pressed_codes.drain());
    }

    /// Clears the state that only lasts for one tick.
    pub(crate) fn clear_frame(&mut self) {
        self.just_pressed_codes.clear();
        self.just_released_codes.clear();
        self.just_pressed.clear();
        self.just_released.clear();
        self.quit_requested = false;
    }

    pub(crate) fn process_event(&mut self, event: &InputEvent) {
        match event {
            InputEvent::Keyboard(keyboard) => match keyboard.state {
                ButtonState::Pressed => {
                    self.press(keyboard.key);
                    self.press_code(keyboard.key_code);
                }
                ButtonState::Released => {
                    self.release_code(keyboard.key_code);
                    self.release(keyboard.key);
                }
            },
            InputEvent::Quit => self.quit_requested = true,
            InputEvent::FocusLost => self.release_all(),
            _ => {}
        }
    }
}
