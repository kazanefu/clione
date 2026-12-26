use clione_core::*;

use super::panic_report::DeferredPanics;
use crate::{TerminalOutput, TerminalRenderer};

/// The set that hands the output frame to the terminal, in `Render`.
pub struct TerminalRenderSet;

impl SystemSet for TerminalRenderSet {}

/// Displays the [`OutputFrame`] on standard output.
///
/// Adding the plugin immediately switches to the alternate screen, hides the cursor,
/// and disables line wrapping. The previous state is restored when the application
/// exits, followed by a short input status report on standard error.
///
/// Frames are written on a separate thread, see [`TerminalOutput`]. A failure to write
/// requests [`AppExit`] and is reported on standard error after the exit.
///
/// Panic messages are held back while the alternate screen is active and printed after
/// the terminal is restored. Panic hooks installed before the plugin do not run for
/// these panics, unless the program is compiled with `panic = "abort"`.
///
/// The [`OutputFrame`] resource must exist, for example from
/// `clione_render::DefaultRenderPlugin`.
///
/// # Panics
///
/// Building the plugin panics if standard output cannot be written.
pub struct TerminalRenderPlugin;

impl Plugin for TerminalRenderPlugin {
    fn build(&self, app: &mut App) {
        // Also enables escape sequences in older Windows consoles.
        #[cfg(windows)]
        let _ = crossterm::ansi_support::supports_ansi();

        let mut renderer = TerminalRenderer::new(std::io::stdout());
        renderer.set_synchronized(true);
        renderer.disable_wrap().expect("failed to disable wrap");
        renderer
            .enter_alternate_screen()
            .expect("failed to enter alternate screen");
        renderer.hide_cursor().expect("failed to hide cursor");
        let output = TerminalOutput::start(
            renderer,
            crate::terminal_size().ok(),
            Some(DeferredPanics::new()),
        )
        .expect("failed to start the terminal output thread");
        app.insert_resource(output);
        app.add_systems_in_set(ScheduleStage::Render, TerminalRenderSet, render)
            .expect("terminal rendering system must be registered once");
        app.add_exit_hook(|world| {
            let output_error = world.resource_mut::<TerminalOutput>().and_then(|output| {
                output.close();
                output.take_error()
            });
            if let Some(error) = output_error {
                eprintln!("clione_terminal: output failed: {error}");
            }
            let input_error = world
                .resource::<crate::TerminalInput>()
                .and_then(|input| input.last_error())
                .map(ToString::to_string);
            if let Some(error) = input_error {
                eprintln!("clione_terminal: input failed: {error}");
            }
            if let Some(input) = world.resource::<crate::TerminalInput>() {
                eprintln!("clione_terminal: input status: {}", input.status_report());
            }
        });
    }
}

fn render(ctx: &mut SystemContext) {
    let resized = ctx.message_reader::<InputEvent>().and_then(|mut reader| {
        reader
            .read()
            .filter_map(|event| match event {
                InputEvent::Resize(size) => Some(*size),
                _ => None,
            })
            .last()
    });
    let Some(output) = ctx.resource::<TerminalOutput>() else {
        return;
    };
    if let Some(size) = resized {
        output.set_terminal_size(size);
    }
    let frame = ctx
        .resource::<OutputFrame>()
        .expect("OutputFrame not found");
    output.submit(&frame.frame);
    if output.is_stopped()
        && let Some(exit) = ctx.resource_mut::<AppExit>()
    {
        exit.request();
    }
}
