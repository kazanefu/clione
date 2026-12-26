/// How the terminal delivers input.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum InputMode {
    /// Delivers every key immediately, without echo.
    #[default]
    Raw,
    /// Restores the ordinary line-based terminal mode.
    ///
    /// Reading lines is not implemented yet, so no input events are produced.
    Line,
}

/// Whether the terminal supports an input feature.
#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyCodeSupport {
    /// The feature is available.
    Supported,
    /// The feature is not available.
    Unsupported,
    /// The availability has not been or cannot be determined.
    #[default]
    Unknown,
}

/// The input features of the terminal.
///
/// `clione_terminal` fills this in during `Startup`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct TerminalCapabilities {
    /// Whether extended keyboard reporting with key codes is active.
    pub key_code: KeyCodeSupport,
    /// Whether key releases are reported.
    ///
    /// Outside Windows this is `Unknown` until the first release arrives.
    pub key_release: KeyCodeSupport,
}

/// A resource with the input settings of the application.
#[derive(Debug, Default, Eq, PartialEq, Clone, Copy)]
pub struct InputSettings {
    /// The requested input mode, applied in the next `PreInput` stage.
    pub mode: InputMode,
    /// The detected terminal features.
    pub capabilities: TerminalCapabilities,
    /// Whether the terminal reports the mouse, applied in the next `PreInput` stage.
    ///
    /// Disabled by default, because it prevents the user from selecting text in the
    /// terminal. See [`MouseInput`](crate::MouseInput).
    pub mouse_capture: bool,
    /// Whether [`KeyboardInput`](crate::KeyboardInput) ignores the repeated presses
    /// of a held key.
    ///
    /// Disabled by default. It only takes effect while
    /// [`TerminalCapabilities::key_release`] is `Supported`, because repeats cannot
    /// be recognized otherwise.
    pub ignore_key_repeat: bool,
    /// Whether [`KeyboardInput`](crate::KeyboardInput) treats upper and lower case
    /// letters as the same key, so that Shift and Caps Lock do not affect controls.
    ///
    /// Disabled by default.
    pub ignore_letter_case: bool,
}

impl InputSettings {
    /// Returns settings for games: mouse capture is enabled, and key repeat and
    /// letter case are ignored.
    ///
    /// The capabilities are unknown until `Startup`, so insert these settings before
    /// the application starts:
    ///
    /// ```
    /// use clione_core::App;
    /// use clione_input::{InputPlugin, InputSettings};
    ///
    /// let mut app = App::new();
    /// app.add_plugins(InputPlugin);
    /// app.insert_resource(InputSettings::game());
    /// ```
    pub fn game() -> Self {
        Self {
            mouse_capture: true,
            ignore_key_repeat: true,
            ignore_letter_case: true,
            ..Self::default()
        }
    }

    /// Requests another input mode.
    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
    }
}
