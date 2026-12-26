//! 2D collision detection for the Clione game engine.
//!
//! [`CollisionPlugin`] checks every entity that has a [`Collider`] and reports
//! overlaps in two ways:
//!
//! - [`CollisionEvent`] messages when a collision starts, persists, or ends.
//! - The [`CollisionState`] resource, which lists the current collisions.
//!
//! Colliders only overlap if they share an area; touching edges do not count.
//! Moving or pushing apart the entities is left to the game.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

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
