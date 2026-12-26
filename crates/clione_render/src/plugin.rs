use clione_core::{Assets, Plugin, ScheduleStage, SystemSet};

use crate::{CellsSprite, ImageSource, PixelCanvas, Sprite, TextSprite};

/// Clears the output frame, in `RenderPrepare`.
pub struct RenderFrameClearSet;

impl SystemSet for RenderFrameClearSet {}

/// Draws sprites into the output frame, in `RenderPrepare`.
///
/// Add systems for custom [`RenderableSprite`](crate::RenderableSprite) types to
/// this set.
pub struct RenderSpritesSet;

impl SystemSet for RenderSpritesSet {}

/// Installs the output frame, an `Assets<&'static str, ImageSource>` collection, and
/// the systems that draw the built-in sprite types.
pub struct DefaultRenderPlugin {
    /// The size of the output frame in cells. It only follows the terminal size if
    /// [`FrameResizePlugin`](crate::FrameResizePlugin) is added.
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
        app.add_systems_in_set(
            ScheduleStage::RenderPrepare,
            RenderSpritesSet,
            crate::render_systems::render_sprite::<PixelCanvas>,
        )
        .expect("pixel canvas render system must be registered once");
    }
}
