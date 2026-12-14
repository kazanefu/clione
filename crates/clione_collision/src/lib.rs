#![warn(missing_docs)]
//! A collision detection library for the clione game engine.

mod collider;
mod context;
mod detection;
mod event;
mod filter;
mod pair;
mod plugin;

pub use collider::{Cells, Circle, Collider, ColliderShape, Rectangle};
pub use context::CollisionContext;
pub use event::CollisionEvent;
pub use filter::{CollisionFilter, CollisionLayer, CollisionLayers};
pub use pair::CollisionPair;
