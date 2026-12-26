use clione_core::Entity;

/// Why a collider could not be included in collision detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionErrorKind {
    /// The entity position or computed shape bounds are not finite.
    NonFiniteBounds,
    /// A circle radius is negative or not finite.
    InvalidCircleRadius,
    /// The corners of an axis-aligned box are not finite or are inverted.
    InvalidAabbBounds,
    /// A rectangle size is negative or not finite, or its rotation is not finite.
    InvalidRectangle,
}

/// A message sent in every update in which a collider is invalid.
///
/// Invalid colliders do not take part in collision detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionError {
    /// The entity whose collider could not be processed.
    pub entity: Entity,
    /// The reason the collider was rejected.
    pub kind: CollisionErrorKind,
}
