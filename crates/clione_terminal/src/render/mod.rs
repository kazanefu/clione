mod output;
mod panic_report;
mod plugin;
mod renderer;
#[cfg(test)]
mod tests;

pub use output::TerminalOutput;
pub use plugin::{TerminalRenderPlugin, TerminalRenderSet};
pub use renderer::TerminalRenderer;

/// Returns the current size of the terminal in cells.
///
/// Use it as the size of the output frame to fill the terminal.
///
/// Fails if the program does not run in a terminal.
pub fn terminal_size() -> std::io::Result<clione_core::Size> {
    let (width, height) = crossterm::terminal::size()?;
    Ok(clione_core::Size::new(width, height))
}
