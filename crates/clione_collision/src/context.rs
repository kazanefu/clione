use clione_core::Vec2;

/// A struct representing the context of a collision detection system.
#[derive(Debug, Clone)]
pub struct CollisionContext {
    /// The position of the collision context in world space.
    pub point: Vec2,
}
