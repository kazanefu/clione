use clione_core::Vec2;

/// An axis-aligned rectangle defined by local minimum and maximum corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    /// The minimum local corner.
    pub min: Vec2,
    /// The maximum local corner.
    pub max: Vec2,
}

impl Rectangle {
    /// Creates a rectangle from its local minimum and maximum corners.
    pub const fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }
}
