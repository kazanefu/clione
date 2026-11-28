/// A signed terminal/grid coordinate.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Vec2i {
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

impl Vec2i {
    /// Creates a integer 2D vector with the given coordinates.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

use crate::math::Vec2;
impl From<Vec2> for Vec2i {
    fn from(value: Vec2) -> Self {
        Self::new(value.x as i32, value.y as i32)
    }
}
