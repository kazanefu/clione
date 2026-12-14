mod cells;
mod circle;
mod rectangle;
mod shape;

pub use cells::Cells;
pub use circle::Circle;
use clione_core::Vec2;
pub use rectangle::Rectangle;
pub use shape::ColliderShape;

/// A component that represents a collider in the physics system.
pub struct Collider {
    /// The shape of the collider.
    pub shape: ColliderShape,
    /// The offset of the collider relative to the entity's position.
    pub offset: Vec2,
}
