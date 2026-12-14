mod broad_phase;
mod narrow_phase;

pub(crate) use broad_phase::generate_candidates;
pub use narrow_phase::colliders_intersect;
pub(crate) use narrow_phase::shape_aabb;

use crate::CollisionFilter;
use clione_core::{Entity, Vec2};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    pub fn new(min: Vec2, max: Vec2) -> Option<Self> {
        (min.is_finite() && max.is_finite() && min.x < max.x && min.y < max.y)
            .then_some(Self { min, max })
    }

    pub const fn center(self) -> Vec2 {
        Vec2::new(
            self.min.x * 0.5 + self.max.x * 0.5,
            self.min.y * 0.5 + self.max.y * 0.5,
        )
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ColliderProxy {
    pub entity: Entity,
    pub origin: Vec2,
    pub aabb: Aabb,
    pub filter: CollisionFilter,
}
