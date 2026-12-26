use clione_core::{GlobalTransform, OutputFrame, SystemContext, Vec2i};

use crate::*;

/// Makes the whole output frame transparent.
///
/// # Panics
///
/// Panics if the [`OutputFrame`] resource does not exist.
pub fn clear_output_frame(ctx: &mut SystemContext) {
    let output_frame = ctx
        .resource_mut::<OutputFrame>()
        .expect("OutputFrame not found");
    output_frame.clear();
}

/// Draws all sprites of type `T` for every active camera.
///
/// [`DefaultRenderPlugin`] registers this for the built-in sprite types. Register it
/// in [`RenderSpritesSet`] for your own [`RenderableSprite`] components:
///
/// ```
/// use clione_core::{App, ScheduleStage, Size};
/// use clione_render::{DefaultRenderPlugin, RenderSpritesSet, RenderableSprite, render_sprite};
/// # use clione_core::{Cell, Layer, Vec2};
/// # struct Tile;
/// # impl RenderableSprite for Tile {
/// #     fn cells(&self) -> Option<&[Cell]> { None }
/// #     fn priority(&self) -> i32 { 0 }
/// #     fn center(&self) -> Vec2 { Vec2::ZERO }
/// #     fn layer(&self) -> Layer { Layer(0) }
/// #     fn active(&self) -> bool { true }
/// #     fn size(&self) -> Size { Size::new(0, 0) }
/// # }
///
/// let mut app = App::new();
/// app.add_plugins(DefaultRenderPlugin {
///     output_frame_size: Size::new(80, 24),
/// });
/// app.add_systems_in_set(
///     ScheduleStage::RenderPrepare,
///     RenderSpritesSet,
///     render_sprite::<Tile>,
/// )
/// .unwrap();
/// ```
///
/// # Panics
///
/// Panics if the [`OutputFrame`] resource does not exist.
pub fn render_sprite<T: RenderableSprite>(ctx: &mut SystemContext) {
    let sprite_query = ctx.query::<(&GlobalTransform, &T)>();
    let camera_query = ctx.query::<(&GlobalTransform, &Camera)>();
    let output_frame = ctx
        .resource_mut::<OutputFrame>()
        .expect("OutputFrame not found");
    for (_, (camera_transform, camera)) in camera_query.iter() {
        if !camera.is_active {
            continue;
        }
        let camera_right_bottom_in_frame = camera.target_rect.min + camera.target_rect.size.into();
        let camera_pos = camera_transform.translation();
        let camera_left_top = camera_pos - camera.center;
        for (_, (sprite_transform, sprite)) in sprite_query.iter() {
            if !camera.layer.contains(&sprite.layer()) || !sprite.active() {
                continue;
            }
            let sprite_pos = sprite_transform.translation();
            let sprite_left_top = sprite_pos - sprite.center();
            let relative_sprite_pos: Vec2i = (sprite_left_top - camera_left_top).into();
            let sprite_size = sprite.size();
            let Some(cells) = sprite.cells() else {
                continue;
            };
            let start_x = (-relative_sprite_pos.x).max(0) as usize;
            let start_y = (-relative_sprite_pos.y).max(0) as usize;

            let end_x =
                (camera_right_bottom_in_frame.x - camera.target_rect.min.x - relative_sprite_pos.x)
                    .min(sprite_size.width as i32)
                    .max(0) as usize;

            let end_y =
                (camera_right_bottom_in_frame.y - camera.target_rect.min.y - relative_sprite_pos.y)
                    .min(sprite_size.height as i32)
                    .max(0) as usize;
            for y in start_y..end_y {
                for x in start_x..end_x {
                    let cell_index = y * sprite_size.width as usize + x;
                    let Some(cell) = cells.get(cell_index) else {
                        continue;
                    };
                    if cell.is_transparent() {
                        continue;
                    }
                    let frame_x = relative_sprite_pos.x + x as i32 + camera.target_rect.min.x;
                    let frame_y = relative_sprite_pos.y + y as i32 + camera.target_rect.min.y;
                    let frame_pos = Vec2i::new(frame_x, frame_y);
                    if frame_pos.x < camera.target_rect.min.x
                        || frame_pos.y < camera.target_rect.min.y
                        || frame_pos.x >= camera_right_bottom_in_frame.x
                        || frame_pos.y >= camera_right_bottom_in_frame.y
                    {
                        continue;
                    }
                    output_frame.set(frame_pos, *cell, camera.order, sprite.priority());
                }
            }
        }
    }
}
