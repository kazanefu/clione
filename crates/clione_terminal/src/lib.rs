//! Terminal input and output for the Clione game engine.
//!
//! - [`TerminalInputPlugin`] reads keys, the mouse, pasted text, and resizes and sends them as
//!   [`InputEvent`](clione_core::InputEvent) messages.
//! - [`TerminalRenderPlugin`] displays the
//!   [`OutputFrame`](clione_core::OutputFrame), writing only the cells that
//!   changed.
//!
//! Both plugins restore the terminal when [`App::run`](clione_core::App::run)
//! exits.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod input;
mod render;

pub use input::{TerminalInput, TerminalInputPlugin, TerminalInputSet, TerminalInputSetupSet};
pub use render::{
    TerminalOutput, TerminalRenderPlugin, TerminalRenderSet, TerminalRenderer, terminal_size,
};
