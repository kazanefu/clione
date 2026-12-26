use std::io;

use clione_input::InputMode;
use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};

/// Tracks the terminal modes enabled for input and restores them when dropped.
#[derive(Default)]
pub(super) struct RawModeGuard {
    raw_mode_active: bool,
    /// Whether raw mode was ever enabled, for the status report.
    raw_mode_was_enabled: bool,
    pub(super) keyboard_enhancement_active: bool,
    keyboard_enhancement_supported: Option<bool>,
    bracketed_paste_active: bool,
    bracketed_paste_supported: Option<bool>,
    focus_change_active: bool,
    mouse_capture_active: bool,
}

impl RawModeGuard {
    pub(super) const fn is_active(&self) -> bool {
        self.raw_mode_active
    }

    pub(super) fn set_mode(&mut self, mode: InputMode) -> io::Result<()> {
        match mode {
            InputMode::Raw => self.enable(),
            InputMode::Line => self.disable(),
        }
    }

    pub(super) fn shutdown(&mut self) -> io::Result<()> {
        self.disable()
    }

    fn enable(&mut self) -> io::Result<()> {
        if !self.raw_mode_active {
            crossterm::terminal::enable_raw_mode()?;
            self.raw_mode_active = true;
            self.raw_mode_was_enabled = true;
        }

        let flags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
            | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES;
        self.keyboard_enhancement_supported = Some(enable_optional_mode(
            &mut self.keyboard_enhancement_active,
            || crossterm::execute!(std::io::stdout(), PushKeyboardEnhancementFlags(flags)),
        )?);

        self.bracketed_paste_supported = Some(enable_optional_mode(
            &mut self.bracketed_paste_active,
            || crossterm::execute!(std::io::stdout(), EnableBracketedPaste),
        )?);
        enable_optional_mode(&mut self.focus_change_active, || {
            crossterm::execute!(std::io::stdout(), EnableFocusChange)
        })?;
        Ok(())
    }

    /// Enables or disables mouse events. They are always disabled outside raw mode.
    pub(super) fn set_mouse_capture(&mut self, enabled: bool) -> io::Result<()> {
        if enabled && self.raw_mode_active {
            enable_optional_mode(&mut self.mouse_capture_active, || {
                crossterm::execute!(std::io::stdout(), EnableMouseCapture)
            })?;
        } else if self.mouse_capture_active {
            crossterm::execute!(std::io::stdout(), DisableMouseCapture)?;
            self.mouse_capture_active = false;
        }
        Ok(())
    }

    pub(super) fn status_report(&self) -> String {
        let raw_mode = if self.raw_mode_active {
            "active"
        } else if self.raw_mode_was_enabled {
            "used and restored"
        } else {
            "not enabled"
        };
        format!(
            "raw_mode={raw_mode}, kitty_keyboard={}, bracketed_paste={}",
            optional_mode_status(
                self.keyboard_enhancement_active,
                self.keyboard_enhancement_supported
            ),
            optional_mode_status(self.bracketed_paste_active, self.bracketed_paste_supported),
        )
    }

    /// Restores every active mode, returning the first error.
    fn disable(&mut self) -> io::Result<()> {
        let mut first_error = None;
        // On Windows the mouse mode restores the console mode that was active before
        // it, so it must end before raw mode does.
        disable_mode(&mut self.mouse_capture_active, &mut first_error, || {
            crossterm::execute!(std::io::stdout(), DisableMouseCapture)
        });
        disable_mode(&mut self.focus_change_active, &mut first_error, || {
            crossterm::execute!(std::io::stdout(), DisableFocusChange)
        });
        disable_mode(&mut self.bracketed_paste_active, &mut first_error, || {
            crossterm::execute!(std::io::stdout(), DisableBracketedPaste)
        });
        disable_mode(
            &mut self.keyboard_enhancement_active,
            &mut first_error,
            || crossterm::execute!(std::io::stdout(), PopKeyboardEnhancementFlags),
        );
        disable_mode(
            &mut self.raw_mode_active,
            &mut first_error,
            crossterm::terminal::disable_raw_mode,
        );
        first_error.map_or(Ok(()), Err)
    }
}

/// Disables a mode if it is active, keeping the first error.
fn disable_mode(
    active: &mut bool,
    first_error: &mut Option<io::Error>,
    disable: impl FnOnce() -> io::Result<()>,
) {
    if !*active {
        return;
    }
    match disable() {
        Ok(()) => *active = false,
        Err(error) => {
            first_error.get_or_insert(error);
        }
    }
}

/// Enables a mode unless it is active, returning whether it is supported.
fn enable_optional_mode(
    active: &mut bool,
    enable: impl FnOnce() -> io::Result<()>,
) -> io::Result<bool> {
    if *active {
        return Ok(true);
    }

    match enable() {
        Ok(()) => {
            *active = true;
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::Unsupported => Ok(false),
        Err(error) => Err(error),
    }
}

fn optional_mode_status(active: bool, supported: Option<bool>) -> &'static str {
    if active {
        "active"
    } else {
        match supported {
            Some(true) => "enabled and restored",
            Some(false) => "unsupported",
            None => "not attempted",
        }
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutdown_is_idempotent_when_raw_mode_is_inactive() {
        let mut guard = RawModeGuard::default();
        guard.shutdown().unwrap();
        guard.shutdown().unwrap();
        assert!(!guard.is_active());
    }

    #[test]
    fn unsupported_optional_mode_falls_back_without_marking_it_active() {
        let mut active = false;
        let supported = enable_optional_mode(&mut active, || {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "unsupported terminal mode",
            ))
        })
        .unwrap();
        assert!(!active);
        assert!(!supported);
    }

    #[test]
    fn other_optional_mode_errors_are_propagated() {
        let mut active = false;
        let error = enable_optional_mode(&mut active, || {
            Err(io::Error::other("terminal write failed"))
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert!(!active);
    }

    #[test]
    fn status_reports_unsupported_features_and_restored_raw_mode() {
        let mut guard = RawModeGuard {
            raw_mode_was_enabled: true,
            keyboard_enhancement_supported: Some(false),
            bracketed_paste_supported: Some(true),
            ..Default::default()
        };
        assert_eq!(
            guard.status_report(),
            "raw_mode=used and restored, kitty_keyboard=unsupported, \
             bracketed_paste=enabled and restored"
        );
        guard.shutdown().unwrap();
    }
}
