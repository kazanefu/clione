use super::{cells::Cells, circle::Circle, rectangle::Rectangle};

/// A shape supported by the 2D collision detector.
#[derive(Debug, Clone, PartialEq)]
pub enum ColliderShape {
    /// A circle centered at the collider's local origin.
    Circle(Circle),
    /// An axis-aligned rectangle in local coordinates.
    Rectangle(Rectangle),
    /// A collection of unit cells in local coordinates.
    Cells(Cells),
}
