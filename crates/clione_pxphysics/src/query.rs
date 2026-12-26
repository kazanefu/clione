use clione_core::{Vec2, Vec2i};

use crate::PixelWorld;

/// Tolerance for boxes that touch a pixel border, to absorb rounding errors.
const EPSILON: f32 = 0.01;

/// Returns the first and last pixel covered by an interval.
fn covered(start: f32, size: f32) -> (i32, i32) {
    let first = (start + EPSILON).floor() as i32;
    let last = (start + size - EPSILON).ceil() as i32 - 1;
    (first, last.max(first))
}

/// The result of [`PixelWorld::raycast`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    /// The solid pixel that was hit.
    pub pixel: Vec2i,
    /// The last pixel in front of it, or the hit pixel itself if the ray starts inside.
    pub before: Vec2i,
    /// The distance from the start.
    pub distance: f32,
}

/// The result of [`PixelWorld::move_box`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxMove {
    /// The new top-left corner.
    pub position: Vec2,
    /// Whether a wall stopped the horizontal movement.
    pub hit_x: bool,
    /// Whether the floor or ceiling stopped the vertical movement.
    pub hit_y: bool,
}

impl PixelWorld {
    /// Finds the first solid or powder pixel on a line.
    ///
    /// Everything outside the world is solid. Returns `None` if nothing is hit or a
    /// coordinate is not finite.
    pub fn raycast(&self, from: Vec2, to: Vec2) -> Option<RayHit> {
        if !from.is_finite() || !to.is_finite() {
            return None;
        }
        // Visits every pixel the line passes through, one border at a time.
        let delta = to - from;
        let mut pixel = Vec2i::new(from.x.floor() as i32, from.y.floor() as i32);
        let axis = |start: f32, delta: f32| {
            let next_border = if delta > 0.0 {
                start.floor() + 1.0 - start
            } else {
                start - start.floor()
            };
            // The fraction of the line up to the next border and between borders.
            if delta == 0.0 {
                (f32::INFINITY, f32::INFINITY)
            } else {
                (next_border / delta.abs(), 1.0 / delta.abs())
            }
        };
        let (mut next_x, step_x) = axis(from.x, delta.x);
        let (mut next_y, step_y) = axis(from.y, delta.y);
        let mut before = pixel;
        let mut fraction = 0.0;
        while fraction <= 1.0 {
            if self.is_solid(pixel) {
                return Some(RayHit {
                    pixel,
                    before,
                    distance: delta.length() * fraction,
                });
            }
            before = pixel;
            if next_x < next_y {
                fraction = next_x;
                next_x += step_x;
                pixel.x += delta.x.signum() as i32;
            } else {
                fraction = next_y;
                next_y += step_y;
                pixel.y += delta.y.signum() as i32;
            }
        }
        None
    }

    /// Returns whether a box touches solid or powder pixels.
    ///
    /// `position` is the top-left corner. Sizes and positions are in pixels.
    pub fn is_box_blocked(&self, position: Vec2, size: Vec2) -> bool {
        let (left, right) = covered(position.x, size.x);
        let (top, bottom) = covered(position.y, size.y);
        self.is_area_blocked(left, right, top, bottom)
    }

    fn is_area_blocked(&self, left: i32, right: i32, top: i32, bottom: i32) -> bool {
        (top..=bottom).any(|y| (left..=right).any(|x| self.blocks(x, y)))
    }

    /// Moves a box, such as a character, until solid or powder pixels stop it.
    ///
    /// `position` is the top-left corner. If the box meets an obstacle that is at most
    /// `step_height` pixels high while moving sideways, it climbs it, so characters can
    /// walk over uneven ground.
    ///
    /// Only pixels that the box newly enters can stop it. A box with solid pixels inside,
    /// for example because sand fell on it, can therefore still leave them.
    ///
    /// ```
    /// use clione_core::{Vec2, Vec2i};
    /// use clione_pxphysics::{Materials, PixelWorld, standard::STONE};
    ///
    /// let mut world = PixelWorld::new(32, 32, Materials::standard(), 1);
    /// world.fill_rect(Vec2i::new(0, 20), Vec2i::new(31, 31), STONE);
    ///
    /// let size = Vec2::new(3.0, 5.0);
    /// let fallen = world.move_box(Vec2::new(4.0, 10.0), size, Vec2::new(0.0, 9.0), 1);
    /// assert_eq!(fallen.position, Vec2::new(4.0, 15.0));
    /// assert!(fallen.hit_y);
    /// ```
    pub fn move_box(&self, position: Vec2, size: Vec2, delta: Vec2, step_height: u32) -> BoxMove {
        let mut result = BoxMove {
            position,
            hit_x: false,
            hit_y: false,
        };
        if !position.is_finite() || !size.is_finite() || !delta.is_finite() {
            return result;
        }
        let (mut top, mut bottom) = covered(position.y, size.y);
        let (mut left, mut right) = covered(position.x, size.x);

        let target = position.x + delta.x;
        let (target_left, target_right) = covered(target, size.x);
        let direction = if delta.x > 0.0 { 1 } else { -1 };
        result.position.x = target;
        loop {
            let entered = if direction > 0 { right + 1 } else { left - 1 };
            let is_past_target = if direction > 0 {
                entered > target_right
            } else {
                entered < target_left
            };
            if is_past_target {
                break;
            }
            let climb = (0..=i32::try_from(step_height).unwrap_or(i32::MAX))
                // There must be room above the current position to climb.
                .take_while(|&height| {
                    height == 0 || !self.is_area_blocked(left, right, top - height, top - height)
                })
                .find(|&height| {
                    !self.is_area_blocked(entered, entered, top - height, bottom - height)
                });
            let Some(climb) = climb else {
                result.hit_x = true;
                result.position.x = if direction > 0 {
                    entered as f32 - size.x
                } else {
                    entered as f32 + 1.0
                };
                break;
            };
            result.position.y -= climb as f32;
            top -= climb;
            bottom -= climb;
            left += direction;
            right += direction;
        }

        let (left, right) = covered(result.position.x, size.x);
        let target = result.position.y + delta.y;
        let (target_top, target_bottom) = covered(target, size.y);
        result.position.y = target;
        if delta.y > 0.0 {
            let floor =
                (bottom + 1..=target_bottom).find(|&y| self.is_area_blocked(left, right, y, y));
            if let Some(floor) = floor {
                result.hit_y = true;
                result.position.y = floor as f32 - size.y;
            }
        } else if delta.y < 0.0 {
            let ceiling = (target_top..top)
                .rev()
                .find(|&y| self.is_area_blocked(left, right, y, y));
            if let Some(ceiling) = ceiling {
                result.hit_y = true;
                result.position.y = ceiling as f32 + 1.0;
            }
        }
        result
    }
}
