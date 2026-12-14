use clione_core::Entity;

/// Why a collider could not be included in collision detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionErrorKind {
    /// The entity position or computed shape bounds are not finite.
    NonFiniteBounds,
    /// A circle radius is negative or not finite.
    InvalidCircleRadius,
    /// Rectangle corners are not finite or are inverted.
    InvalidRectangleBounds,
}

/// A diagnostic message emitted for an invalid collider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionError {
    /// The entity whose collider could not be processed.
    pub entity: Entity,
    /// The reason the collider was rejected.
    pub kind: CollisionErrorKind,
}
