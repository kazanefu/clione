//! Keyboard, mouse, and text input state for the Clione game engine.
//!
//! [`InputPlugin`] turns [`InputEvent`](clione_core::InputEvent) messages into
//! resources that systems can query during `Update`: [`KeyboardInput`],
//! [`MouseInput`], and [`TextInput`].
//!
//! This crate does not read the terminal itself. An input source such as
//! `clione_terminal::TerminalInputPlugin` has to send the messages.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod keyboard;
mod mouse;
mod plugin;
mod settings;
mod text;

pub use keyboard::{KeyIdentifier, KeyboardInput};
pub use mouse::MouseInput;
pub use plugin::{InputPlugin, InputProcessingSet, InputResetSet};
pub use settings::{InputMode, InputSettings, KeyCodeSupport, TerminalCapabilities};
pub use text::TextInput;

#[cfg(test)]
mod tests;
