use clione_core::{App, Plugin, ScheduleStage, SystemContext, SystemSet, Vec2i};
use clione_render::{PixelCanvas, RenderSpritesSet};

use crate::PixelWorld;

/// The set that simulates the pixel worlds, in `FixedUpdate`.
pub struct PixelPhysicsSet;

/// The set that draws the pixel worlds into their canvases, in `RenderPrepare`.
///
/// It runs before [`RenderSpritesSet`]. Order your own drawing into the same canvas
/// between these sets.
pub struct PixelDrawSet;

impl SystemSet for PixelPhysicsSet {}
impl SystemSet for PixelDrawSet {}

/// A component that shows an entity's [`PixelWorld`] in its [`PixelCanvas`].
///
/// The value is the world position at the top left of the canvas. Change it to scroll.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PixelView(pub Vec2i);

/// Simulates and draws the [`PixelWorld`] components of all entities.
///
/// Every world advances by one step per `FixedUpdate`, so
/// [`FixedTime`](clione_core::FixedTime) sets the speed. Consider
/// [`FixedTime::set_max_steps`](clione_core::FixedTime::set_max_steps) for large worlds,
/// so that a slow computer slows down the simulation instead of blocking the game.
///
/// Drawing also requires a [`PixelView`], a [`PixelCanvas`], and the rendering plugin.
pub struct PixelPhysicsPlugin;

impl Plugin for PixelPhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems_in_set(ScheduleStage::FixedUpdate, PixelPhysicsSet, step_worlds)
            .expect("pixel physics system must be registered once");
        app.add_set_dependency(PixelDrawSet, RenderSpritesSet)
            .expect("pixel worlds must be drawn before sprites");
        app.add_systems_in_set(ScheduleStage::RenderPrepare, PixelDrawSet, draw_worlds)
            .expect("pixel drawing system must be registered once");
    }
}

fn step_worlds(context: &mut SystemContext) {
    let mut worlds = context.query_mut::<&mut PixelWorld>();
    for (_, world) in worlds.iter_mut() {
        if !world.paused {
            world.step();
        }
    }
}

fn draw_worlds(context: &mut SystemContext) {
    let mut worlds = context.query_mut::<(&PixelWorld, &PixelView, &mut PixelCanvas)>();
    for (_, (world, view, canvas)) in worlds.iter_mut() {
        if canvas.active {
            world.draw(canvas, view.0);
        }
    }
}
