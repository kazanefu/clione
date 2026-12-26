mod aabb;
mod cells;
mod circle;
mod rectangle;
mod shape;

use crate::CollisionFilter;
pub use aabb::Aabb;
pub use cells::Cells;
pub use circle::Circle;
use clione_core::Vec2;
use clione_render::Image;
pub use rectangle::Rectangle;
pub use shape::ColliderShape;

/// A 2D collider component.
#[derive(Debug, Clone, PartialEq)]
pub struct Collider {
    /// The shape of the collider.
    pub shape: ColliderShape,
    /// The local offset of the collider from its entity's world position.
    ///
    /// The offset of a [`Rectangle`] rotates with the entity. Offsets of other
    /// shapes are not rotated.
    pub offset: Vec2,
    /// The collision-layer membership and filtering rules.
    pub filter: CollisionFilter,
}

impl Collider {
    /// Creates a collider with zero offset and the default collision filter.
    pub fn new(shape: ColliderShape) -> Self {
        Self {
            shape,
            offset: Vec2::ZERO,
            filter: CollisionFilter::default(),
        }
    }

    /// Creates a cell collider from the non-transparent cells in an image.
    pub fn from_image(image: &Image) -> Self {
        Self::new(ColliderShape::Cells(Cells::from_image(image)))
    }

    /// Sets the collider's local offset.
    pub fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = offset;
        self
    }

    /// Sets the collider's collision filter.
    pub fn with_filter(mut self, filter: CollisionFilter) -> Self {
        self.filter = filter;
        self
    }
}

impl From<&Image> for Collider {
    fn from(image: &Image) -> Self {
        Self::from_image(image)
    }
}

impl From<Image> for Collider {
    fn from(image: Image) -> Self {
        Self::from_image(&image)
    }
}
