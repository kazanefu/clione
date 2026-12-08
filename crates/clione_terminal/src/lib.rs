//! default terminal module for the clione project.
//! This module provides the default terminal implementation for the clione engine, including terminal rendering and input handling.
#![warn(missing_docs)]

mod input;
mod plugin;
mod render;

pub use render::{TerminalRenderPlugin, TerminalRenderer};
