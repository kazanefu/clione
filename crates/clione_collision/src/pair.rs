use clione_core::Entity;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

/// Two distinct entities involved in a collision, regardless of their order.
///
/// Pairs created from `(a, b)` and `(b, a)` are equal. Which entity ends up in
/// which field says nothing about its role in the collision, so check both.
#[derive(Debug, Clone, Copy)]
pub struct CollisionPair {
    /// The first entity in the collision pair.
    pub a: Entity,
    /// The second entity in the collision pair.
    pub b: Entity,
}

impl CollisionPair {
    /// Creates a pair ordered by entity index and generation.
    ///
    /// Returns `None` when both handles refer to the same entity.
    pub fn new(a: Entity, b: Entity) -> Option<Self> {
        match entity_key(a).cmp(&entity_key(b)) {
            Ordering::Less => Some(Self { a, b }),
            Ordering::Greater => Some(Self { a: b, b: a }),
            Ordering::Equal => None,
        }
    }
}

impl Ord for CollisionPair {
    fn cmp(&self, other: &Self) -> Ordering {
        pair_key(*self).cmp(&pair_key(*other))
    }
}

impl PartialEq for CollisionPair {
    fn eq(&self, other: &Self) -> bool {
        pair_key(*self) == pair_key(*other)
    }
}

impl Eq for CollisionPair {}

impl Hash for CollisionPair {
    fn hash<H: Hasher>(&self, state: &mut H) {
        pair_key(*self).hash(state);
    }
}

impl PartialOrd for CollisionPair {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn entity_key(entity: Entity) -> (u32, u32) {
    (entity.index(), entity.generation())
}

fn pair_key(pair: CollisionPair) -> ((u32, u32), (u32, u32)) {
    let a = entity_key(pair.a);
    let b = entity_key(pair.b);
    if a <= b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use clione_core::World;

    use super::*;

    #[test]
    fn pairs_are_canonical_and_reject_self_collisions() {
        let mut world = World::new();
        let a = world.spawn();
        let b = world.spawn();
        assert_eq!(CollisionPair::new(a, b), CollisionPair::new(b, a));
        assert_eq!(CollisionPair { a, b }, CollisionPair { a: b, b: a });
        assert_eq!(CollisionPair::new(a, a), None);
    }
}
