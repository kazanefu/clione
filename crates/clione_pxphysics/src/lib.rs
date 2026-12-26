//! Falling-sand pixel physics for the Clione game engine.
//!
//! A [`PixelWorld`] is a grid in which every pixel is a material that falls, flows,
//! rises, burns, or reacts with its neighbors. Regions at rest are not simulated, so
//! large worlds are cheap while little happens in them.
//!
//! - [`Materials`] defines how materials behave. [`Materials::standard`] contains the
//!   common ones listed in [`standard`], and games can add their own.
//! - [`PixelWorld::explode`] and [`PixelWorld::collapse_fragments`] destroy terrain,
//!   and [`PixelWorld::spawn_particle`] throws matter through the air.
//! - [`PixelWorld::move_box`] and [`PixelWorld::raycast`] let characters and
//!   projectiles collide with the terrain.
//! - [`PixelPhysicsPlugin`] simulates all [`PixelWorld`] components and draws those with
//!   a [`PixelView`] into their [`PixelCanvas`](clione_render::PixelCanvas).
//!
//! The world also works without the plugin:
//!
//! ```
//! use clione_core::Vec2i;
//! use clione_pxphysics::{Materials, PixelWorld, standard::SAND};
//!
//! let mut world = PixelWorld::new(32, 16, Materials::standard(), 1);
//! world.set(Vec2i::new(5, 0), SAND);
//! for _ in 0..20 {
//!     world.step();
//! }
//! // The sand has reached the bottom.
//! assert_eq!(world.get(Vec2i::new(5, 15)), Some(SAND));
//! ```

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod destruction;
mod material;
mod particle;
mod plugin;
mod query;
mod random;
pub mod standard;
mod world;

pub use destruction::Explosion;
pub use material::{Decay, Flammability, Material, MaterialId, MaterialKind, Materials, Reaction};
pub use particle::Particle;
pub use plugin::{PixelDrawSet, PixelPhysicsPlugin, PixelPhysicsSet, PixelView};
pub use query::{BoxMove, RayHit};
pub use world::PixelWorld;

#[cfg(test)]
mod tests;
