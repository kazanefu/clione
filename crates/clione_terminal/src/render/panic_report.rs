//! Keeps panic messages readable.
//!
//! A message printed while the alternate screen is active disappears with it.

use std::{
    backtrace::{Backtrace, BacktraceStatus},
    io::Write,
    panic::PanicHookInfo,
    sync::{Mutex, Once, PoisonError},
};

struct Report {
    /// The number of outputs that currently use the terminal.
    active: usize,
    messages: Vec<String>,
}

static REPORT: Mutex<Report> = Mutex::new(Report {
    active: 0,
    messages: Vec::new(),
});
static INSTALL_HOOK: Once = Once::new();

/// Holds back panic messages while it exists and prints them when dropped.
pub(super) struct DeferredPanics(());

impl DeferredPanics {
    pub(super) fn new() -> Self {
        INSTALL_HOOK.call_once(|| {
            let previous_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                if cfg!(panic = "abort") {
                    // Nothing is dropped, so this is the last chance to restore it.
                    if is_active() {
                        restore_terminal_directly();
                    }
                    previous_hook(info);
                } else if !defer(info) {
                    previous_hook(info);
                }
            }));
        });
        REPORT.lock().unwrap_or_else(PoisonError::into_inner).active += 1;
        Self(())
    }
}

impl Drop for DeferredPanics {
    fn drop(&mut self) {
        let messages = {
            let mut report = REPORT.lock().unwrap_or_else(PoisonError::into_inner);
            report.active -= 1;
            if report.active > 0 {
                return;
            }
            std::mem::take(&mut report.messages)
        };
        for message in messages {
            // Raw mode may still be active, which disables the carriage returns.
            eprint!("{}\r\n", message.replace('\n', "\r\n"));
        }
    }
}

fn is_active() -> bool {
    REPORT.lock().unwrap_or_else(PoisonError::into_inner).active > 0
}

/// Stores the message, returning `false` if no output is active.
fn defer(info: &PanicHookInfo<'_>) -> bool {
    if !is_active() {
        return false;
    }
    let thread = std::thread::current();
    let mut message = format!("thread '{}' {info}", thread.name().unwrap_or("<unnamed>"));
    let backtrace = Backtrace::capture();
    if backtrace.status() == BacktraceStatus::Captured {
        message.push_str(&format!("\nstack backtrace:\n{backtrace}"));
    }
    REPORT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .messages
        .push(message);
    true
}

fn restore_terminal_directly() {
    let mut stdout = std::io::stdout();
    let _ = crossterm::execute!(stdout, crossterm::event::DisableMouseCapture);
    let _ = stdout.write_all(b"\x1b[?2026l\x1b[0m\x1b[?1049l\x1b[?25h\x1b[?7h");
    let _ = stdout.flush();
    let _ = crossterm::terminal::disable_raw_mode();
}
