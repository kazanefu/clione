//! default input module for clione engine, including keyboard input and text input.

#![warn(missing_docs)]

mod keyboard;
mod plugin;
mod settings;
mod text;

pub use keyboard::{KeyIdentifier, KeyboardInput};
pub use plugin::{InputPlugin, InputProcessingSet, InputResetSet};
pub use settings::{InputMode, InputSettings, KeyCodeSupport, TerminalCapabilities};
pub use text::TextInput;

#[cfg(test)]
mod tests;
