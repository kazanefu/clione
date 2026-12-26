use clione_core::Vec2;

/// An axis-aligned box defined by local minimum and maximum corners.
///
/// It never rotates, which makes it cheaper to test than a
/// [`Rectangle`](crate::Rectangle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    /// The minimum local corner.
    pub min: Vec2,
    /// The maximum local corner.
    pub max: Vec2,
}

impl Aabb {
    /// Creates a box from its local minimum and maximum corners.
    pub const fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }
}
