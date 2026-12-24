use clione_core::{GlobalTransform, OutputFrame, SystemContext, Vec2i};

use crate::*;

/// Clears the output frame by filling it with empty cells.
pub fn clear_output_frame(ctx: &mut SystemContext) {
    let output_frame = ctx
        .resource_mut::<OutputFrame>()
        .expect("OutputFrame not found");
    output_frame.clear();
}

/// Renders a sprite to the output frame.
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
            for y in 0..sprite_size.height as usize {
                for x in 0..sprite_size.width as usize {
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
