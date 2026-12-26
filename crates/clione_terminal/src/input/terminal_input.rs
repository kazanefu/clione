use std::{io, time::Duration};

use clione_core::InputEvent;
use clione_input::InputMode;

use super::{key_convert, raw_mode::RawModeGuard};

/// Keeps a sustained input stream from blocking the game loop.
const MAX_EVENTS_PER_TICK: usize = 256;

/// A resource that owns the terminal input modes and polls events.
///
/// [`TerminalInputPlugin`](crate::TerminalInputPlugin) drives it. Change the input
/// mode through [`InputSettings`](clione_input::InputSettings), because the plugin
/// applies that setting in every tick.
///
/// The terminal modes are restored when this value is dropped.
#[derive(Default)]
pub struct TerminalInput {
    pub(super) mode: RawModeGuard,
    current_mode: InputMode,
    last_error: Option<io::Error>,
    ctrl_c_handler_error: Option<String>,
    pub(super) event_buffer: Vec<InputEvent>,
}

impl TerminalInput {
    /// Returns whether raw mode is currently enabled by this instance.
    pub const fn is_raw_mode_active(&self) -> bool {
        self.mode.is_active()
    }

    /// Returns the last input error without clearing it.
    pub fn last_error(&self) -> Option<&io::Error> {
        self.last_error.as_ref()
    }

    /// Returns the last input error and clears it.
    pub fn take_error(&mut self) -> Option<io::Error> {
        self.last_error.take()
    }

    /// Switches the terminal input mode.
    ///
    /// Leaving raw mode restores the ordinary terminal mode.
    pub fn set_mode(&mut self, mode: InputMode) -> io::Result<()> {
        self.mode.set_mode(mode)?;
        self.current_mode = mode;
        Ok(())
    }

    /// Enables or disables mouse events, which are only available in raw mode.
    pub fn set_mouse_capture(&mut self, enabled: bool) -> io::Result<()> {
        self.mode.set_mouse_capture(enabled)
    }

    /// Polls up to 256 currently available terminal events.
    ///
    /// Returns immediately when there is no pending input, and returns no
    /// events unless raw mode is active.
    pub fn poll_events(&mut self) -> io::Result<&[InputEvent]> {
        self.event_buffer.clear();
        if !self.mode.is_active() {
            return Ok(&self.event_buffer);
        }

        let mut polled = 0;
        while polled < MAX_EVENTS_PER_TICK && crossterm::event::poll(Duration::ZERO)? {
            polled += 1;
            key_convert::convert_event(crossterm::event::read()?, &mut self.event_buffer);
        }
        Ok(&self.event_buffer)
    }

    /// Restores the ordinary terminal input mode.
    ///
    /// Calling it repeatedly has no effect.
    pub fn shutdown(&mut self) -> io::Result<()> {
        self.mode.shutdown()
    }

    pub(crate) fn set_ctrl_c_handler_result(&mut self, result: Result<(), String>) {
        self.ctrl_c_handler_error = result.err();
    }

    pub(crate) fn status_report(&self) -> String {
        let ctrl_c_handler = self.ctrl_c_handler_error.as_ref().map_or_else(
            || "installed".to_owned(),
            |error| format!("unavailable ({error})"),
        );
        let last_error = self
            .last_error
            .as_ref()
            .map_or_else(|| "none".to_owned(), ToString::to_string);
        format!(
            "mode={:?}, {}, ctrl_c_handler={ctrl_c_handler}, last_error={last_error}",
            self.current_mode,
            self.mode.status_report()
        )
    }

    pub(super) fn record_error(&mut self, error: io::Error) {
        self.last_error = Some(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_poll_is_empty_and_shutdown_is_idempotent() {
        let mut input = TerminalInput::default();
        input.shutdown().unwrap();
        input.shutdown().unwrap();
        assert!(input.poll_events().unwrap().is_empty());
        assert!(!input.is_raw_mode_active());
    }
}
