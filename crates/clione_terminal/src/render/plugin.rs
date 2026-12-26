use std::io::Stdout;

use clione_core::*;

use crate::TerminalRenderer;

/// The set that writes the output frame to the terminal, in `Render`.
pub struct TerminalRenderSet;

impl SystemSet for TerminalRenderSet {}

/// Displays the [`OutputFrame`] on standard output.
///
/// Adding the plugin immediately switches to the alternate screen, hides the cursor,
/// and disables line wrapping. The previous state is restored when the application
/// exits, followed by a short input status report on standard error.
///
/// The [`OutputFrame`] resource must exist, for example from
/// `clione_render::DefaultRenderPlugin`.
///
/// # Panics
///
/// Building the plugin or rendering panics if standard output cannot be written.
pub struct TerminalRenderPlugin;

impl Plugin for TerminalRenderPlugin {
    fn build(&self, app: &mut App) {
        let stdout = std::io::stdout();
        let mut renderer = TerminalRenderer::new(stdout);
        renderer.disable_wrap().expect("failed to disable wrap");
        renderer
            .enter_alternate_screen()
            .expect("failed to enter alternate screen");
        renderer.hide_cursor().expect("failed to hide cursor");
        app.insert_resource(renderer);
        app.add_systems_in_set(ScheduleStage::Render, TerminalRenderSet, render)
            .expect("terminal rendering system must be registered once");
        app.add_exit_hook(|world| {
            let restore_error = world
                .resource_mut::<TerminalRenderer<Stdout>>()
                .and_then(|renderer| renderer.restore_terminal().err());
            if let Some(error) = restore_error {
                eprintln!("clione_terminal: failed to restore terminal: {error}");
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
    let Some(renderer) = ctx.resource_mut::<TerminalRenderer<Stdout>>() else {
        return;
    };
    let frame = ctx.resource::<OutputFrame>().unwrap();
    renderer
        .render(&frame.frame)
        .expect("failed to render frame");
}
