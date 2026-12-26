use clione_core::Vec2;

/// Additional information about a collision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionContext {
    /// A representative world-space point: the midpoint between the centers of the
    /// two bounding boxes. It is not necessarily inside both shapes.
    pub point: Vec2,
}
