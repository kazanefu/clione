mod broad_phase;
mod geometry;
mod narrow_phase;

pub(crate) use broad_phase::{BroadPhase, Candidate};
pub(crate) use geometry::{Bounds, WorldShape, rotate};
pub use narrow_phase::colliders_intersect;
pub(crate) use narrow_phase::world_shapes_intersect;

use crate::CollisionFilter;
use clione_core::Entity;

/// A collider prepared for one update, with its shape placed in the world.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ColliderProxy<'a> {
    pub entity: Entity,
    pub shape: WorldShape<'a>,
    pub filter: CollisionFilter,
}
