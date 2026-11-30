use clione_core::{Assets, Plugin, ScheduleStage};

use crate::image::ImageSource;

/// A default render plugin that adds the necessary resources for rendering.
pub struct DefaultRenderPlugin {
    /// The output frame size for the render plugin.
    pub output_frame_size: clione_core::Size,
}

impl Plugin for DefaultRenderPlugin {
    fn build(&self, app: &mut clione_core::App) {
        app.insert_resource(Assets::<&'static str, ImageSource>::new());
        app.insert_resource(clione_core::OutputFrame::new(self.output_frame_size));
        app.add_systems(
            ScheduleStage::RenderPrepare,
            crate::render_systems::render_sprite,
        );
    }
}
