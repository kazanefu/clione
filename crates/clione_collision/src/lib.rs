#![warn(missing_docs)]
//! A collision detection library for the clione game engine.

mod collider;
mod context;
mod detection;
mod error;
mod event;
mod filter;
mod pair;
mod parallel_config;
mod plugin;
mod spatial_hash_config;
mod state;

pub use collider::{Aabb, Cells, Circle, Collider, ColliderShape, Rectangle};
pub use context::CollisionContext;
pub use detection::colliders_intersect;
pub use error::{CollisionError, CollisionErrorKind};
pub use event::CollisionEvent;
pub use filter::{CollisionFilter, CollisionLayer, CollisionLayers};
pub use pair::CollisionPair;
pub use parallel_config::ParallelCollisionConfig;
pub use plugin::{CollisionPlugin, CollisionSet};
pub use spatial_hash_config::{SpatialHashConfig, SpatialHashConfigError};
pub use state::CollisionState;
