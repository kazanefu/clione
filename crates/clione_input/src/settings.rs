/// An input mode for the terminal.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum InputMode {
    /// Receives input immediately without waiting for a newline.
    #[default]
    Raw,
    /// Uses canonical terminal input. Line collection is not currently implemented.
    Line,
}

/// A key code mode for the terminal.
#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyCodeSupport {
    /// Terminal events provide standardized key codes for non-character keys.
    Supported,
    /// Terminal events do not provide standardized key codes.
    Unsupported,
    /// The availability of key codes is unknown.
    #[default]
    Unknown,
}

/// A terminal capability for input handling.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct TerminalCapabilities {
    /// Whether terminal events provide standardized key codes for non-character keys.
    pub key_code: KeyCodeSupport,
    /// Whether terminal events provide release events for keys.
    pub key_release: KeyCodeSupport,
}

/// `Resource` settings for input handling in the terminal.
#[derive(Debug, Default, Eq, PartialEq, Clone, Copy)]
pub struct InputSettings {
    /// The input mode for the terminal.
    pub mode: InputMode,
    /// The terminal capabilities for input handling.
    pub capabilities: TerminalCapabilities,
}

impl InputSettings {
    /// Changes the terminal input mode.
    pub fn set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
    }
}
