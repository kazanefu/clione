use std::io::Stdout;

use clione_core::*;

use crate::TerminalRenderer;

/// A plugin that adds terminal rendering to the app.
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
        app.add_systems(ScheduleStage::Render, render);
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
