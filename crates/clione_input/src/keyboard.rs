use std::collections::HashSet;

use clione_core::{ButtonState, InputEvent, InputState, Key, KeyCode};

/// A resource with the state of all keys in the current tick.
///
/// Keys can be looked up by [`Key`] or by [`KeyCode`]. Key repeat counts as a new
/// press.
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
        keyboard_input.pressed.contains(self)
    }
    fn just_pressed(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input.just_pressed.contains(self)
    }
    fn just_released(&self, keyboard_input: &KeyboardInput) -> bool {
        keyboard_input.just_released.contains(self)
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
    pub(crate) fn press_code(&mut self, key: Option<KeyCode>) {
        let Some(key) = key else {
            return;
        };
        self.pressed_codes.insert(key);
        self.just_released_codes.remove(&key);
        self.just_pressed_codes.insert(key);
    }

    pub(crate) fn release_code(&mut self, key: Option<KeyCode>) {
        let Some(key) = key else {
            return;
        };
        if self.pressed_codes.remove(&key) {
            self.just_pressed_codes.remove(&key);
            self.just_released_codes.insert(key);
        }
    }

    pub(crate) fn press(&mut self, key: Key) {
        self.pressed.insert(key);
        self.just_released.remove(&key);
        self.just_pressed.insert(key);
    }

    pub(crate) fn release(&mut self, key: Key) {
        if self.pressed.remove(&key) {
            self.just_pressed.remove(&key);
            self.just_released.insert(key);
        }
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
            InputEvent::Text(_) | InputEvent::Resize(_) => {}
        }
    }
}
