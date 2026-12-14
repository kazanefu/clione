use clione_core::Entity;
/// A struct representing a pair of entities involved in a collision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionPair {
    /// The first entity in the collision pair.
    pub a: Entity,
    /// The second entity in the collision pair.
    pub b: Entity,
}
