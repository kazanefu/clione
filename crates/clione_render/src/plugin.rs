use clione_core::{Assets, Plugin, ScheduleStage};

use crate::{Sprite, TextSprite, image::ImageSource};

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
            crate::render_systems::clear_output_frame,
        );
        app.add_systems(
            ScheduleStage::RenderPrepare,
            crate::render_systems::render_sprite::<Sprite>,
        )
        .add_systems(
            ScheduleStage::RenderPrepare,
            crate::render_systems::render_sprite::<TextSprite>,
        );
        let _ = app.add_dependency(
            app.system_id(crate::render_systems::clear_output_frame)
                .expect("clear_output_frame system not found"),
            app.system_id(crate::render_systems::render_sprite::<Sprite>)
                .expect("render_sprite::<Sprite> system not found"),
        );
        let _ = app.add_dependency(
            app.system_id(crate::render_systems::clear_output_frame)
                .expect("clear_output_frame system not found"),
            app.system_id(crate::render_systems::render_sprite::<TextSprite>)
                .expect("render_sprite::<TextSprite> system not found"),
        );
    }
}
