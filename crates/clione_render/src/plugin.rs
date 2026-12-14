use clione_core::{Assets, Plugin, ScheduleStage, SystemSet};

use crate::{CellsSprite, ImageSource, Sprite, TextSprite};

/// Clears the output frame before sprite systems render into it.
pub struct RenderFrameClearSet;

impl SystemSet for RenderFrameClearSet {}

/// Renders sprite components into the output frame.
pub struct RenderSpritesSet;

impl SystemSet for RenderSpritesSet {}

/// A default render plugin that adds the necessary resources for rendering.
pub struct DefaultRenderPlugin {
    /// The output frame size for the render plugin.
    pub output_frame_size: clione_core::Size,
}

impl Plugin for DefaultRenderPlugin {
    fn build(&self, app: &mut clione_core::App) {
        app.insert_resource(Assets::<&'static str, ImageSource>::new());
        app.insert_resource(clione_core::OutputFrame::new(self.output_frame_size));
        app.add_set_dependency(RenderFrameClearSet, RenderSpritesSet)
            .expect("render system sets must have an acyclic order");
        app.add_systems_in_set(
            ScheduleStage::RenderPrepare,
            RenderFrameClearSet,
            crate::render_systems::clear_output_frame,
        )
        .expect("output frame clear system must be registered once");
        app.add_systems_in_set(
            ScheduleStage::RenderPrepare,
            RenderSpritesSet,
            crate::render_systems::render_sprite::<Sprite>,
        )
        .expect("sprite render system must be registered once");
        app.add_systems_in_set(
            ScheduleStage::RenderPrepare,
            RenderSpritesSet,
            crate::render_systems::render_sprite::<TextSprite>,
        )
        .expect("text sprite render system must be registered once");
        app.add_systems_in_set(
            ScheduleStage::RenderPrepare,
            RenderSpritesSet,
            crate::render_systems::render_sprite::<CellsSprite>,
        )
        .expect("cell sprite render system must be registered once");
    }
}
