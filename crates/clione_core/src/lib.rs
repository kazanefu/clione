//! A small, dependency-free ECS foundation for terminal game engines.
//!
//! - [`App`] owns a [`World`] and a [`Schedule`] and runs the game loop.
//! - [`World`] stores entities, components, resources, and messages.
//! - [`SystemContext`] gives a system access to queries, resources, messages,
//!   and deferred [`Commands`].
//! - [`Plugin`] bundles the setup of one feature.
//! - [`Transform`] and [`GlobalTransform`] place entities in a hierarchy once
//!   [`CorePlugins`] is installed.
//!
//! This crate never accesses the terminal. It only defines the shared types,
//! such as [`Frame`] and [`InputEvent`], that the input, render, and terminal
//! crates exchange.
//!
//! # Example
//!
//! ```
//! use clione_core::{App, ScheduleStage, SystemContext};
//!
//! struct Position(i32);
//! struct Velocity(i32);
//!
//! let mut app = App::new();
//! let entity = app.world_mut().spawn();
//! app.world_mut().insert(entity, Position(0));
//! app.world_mut().insert(entity, Velocity(2));
//!
//! app.add_systems(ScheduleStage::Update, |context: &mut SystemContext| {
//!     let mut query = context.query_mut::<(&mut Position, &Velocity)>();
//!     for (_entity, (position, velocity)) in query.iter_mut() {
//!         position.0 += velocity.0;
//!     }
//! });
//!
//! app.update();
//! assert_eq!(app.world().get::<Position>(entity).unwrap().0, 2);
//! ```
//!
//! # Using the world and schedule directly
//!
//! [`App`] is optional. Tests and tools can drive a schedule themselves:
//!
//! ```
//! use clione_core::{Schedule, ScheduleStage, World};
//!
//! let mut world = World::new();
//! world.insert_resource(0_u32);
//! let mut schedule = Schedule::new();
//! schedule.add_system(ScheduleStage::Update, |world: &mut World| {
//!     *world.resource_mut::<u32>().unwrap() += 1;
//! });
//! schedule.run(&mut world);
//! assert_eq!(world.resource::<u32>(), Some(&1));
//! ```
#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod app;
mod assets;
mod commands;
mod entity;
mod events;
mod hierarchy;
mod math;
mod plugin;
mod query;
mod schedule;
mod state;
mod storage;
mod system_param;
mod time;
mod transform;
mod types;
mod world;

pub use app::{App, AppExit, init_state};
pub use assets::{Assets, Handle};
pub use commands::Commands;
pub use entity::Entity;
pub use events::{Events, MessageReader, MessageWriter, Messages};
pub use hierarchy::{Children, Parent};
pub use math::{Affine2, Mat2, Vec2, Vec2i, scalar::*};
pub use plugin::{CorePlugins, Plugin};
pub use query::{
    Added, Changed, Query, Query2, QueryMut, QueryMutIter, QueryMutSpec, QuerySpec, With, Without,
};
pub use schedule::{
    IntoScheduleTarget, OnEnter, OnEvent, OnExit, OnMessage, ParamSystem, ReadOnlySystem, Schedule,
    ScheduleError, ScheduleStage, ScheduleTarget, System, SystemId, SystemSet,
};
pub use state::State;
pub use system_param::SystemContext;
pub use time::{FixedTime, FrameRateLimit, Time, VirtualTime};
pub use transform::{GlobalTransform, Transform, TransformPlugin, TransformPropagationSet};
pub use types::{
    ButtonState, Cell, Color, Frame, InputEvent, InputState, Key, KeyCode, KeyboardEvent,
    KeyboardModifiers, Layer, MouseButton, MouseEvent, MouseEventKind, OutputFrame, Rect, Size,
    TerminalSize, char_width, text_width,
};
pub use world::{World, WorldError};

#[cfg(test)]
mod tests;
