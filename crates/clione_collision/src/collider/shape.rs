use super::{cells::Cells, circle::Circle, rectangle::Rectangle};

/// An enum representing different shapes that can be used for collision detection.
pub enum ColliderShape {
    /// A circle shape defined by its radius.
    Circle(Circle),
    /// A rectangle shape defined by its min and max (top-left corner and bottom-right corner) coordinates.
    Rectangle(Rectangle),
    /// A collection of cells that can be used for collision detection.
    Cells(Cells),
}
