use clione_core::Vec2;

/// A rectangle defined by its minimum and maximum corners.
/// The `min` corner represents the top-left corner of the rectangle, while the `max` corner represents the bottom-right corner.
/// `min` and `max` are both relative to the rectangle's position, which is typically defined by its center point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    /// The minimum corner of the rectangle (top-left).
    pub min: Vec2,
    /// The maximum corner of the rectangle (bottom-right).
    pub max: Vec2,
}

impl Rectangle {
    /// Creates a new rectangle from its minimum and maximum corners.
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }
}
