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
    pub key_release: KeyCodeSupport,
}

/// A resource with the input settings of the application.
#[derive(Debug, Default, Eq, PartialEq, Clone, Copy)]
pub struct InputSettings {
    /// The requested input mode, applied in the next `PreInput` stage.
    pub mode: InputMode,
    /// The detected terminal features.
    pub capabilities: TerminalCapabilities,
}

impl InputSettings {
    /// Requests another input mode.
    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
    }
}
