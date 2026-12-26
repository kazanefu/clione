use clione_core::Vec2;

/// A rectangle that rotates with its entity.
///
/// The rectangle is centered at the collider's local origin. Use
/// [`Aabb`](crate::Aabb) when rotation is not needed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    /// The full width and height.
    pub size: Vec2,
    /// Rotation in radians, added to the rotation of the entity.
    pub rotation: f32,
}

impl Rectangle {
    /// Creates a rectangle with the given full width and height.
    pub const fn new(size: Vec2) -> Self {
        Self {
            size,
            rotation: 0.0,
        }
    }

    /// Sets the rotation relative to the entity, in radians.
    pub const fn with_rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }
}
