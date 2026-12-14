use clione_core::Vec2;

/// Additional information associated with a collision event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionContext {
    /// A representative world-space point, currently the midpoint of the two
    /// collider AABB centers.
    pub point: Vec2,
}
