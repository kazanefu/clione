//! A small, dependency-free ECS foundation for terminal game engines.
//!
//! A typical tick creates or updates entities through systems:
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
pub use time::{FixedTime, Time, VirtualTime};
pub use transform::{GlobalTransform, Transform, TransformPlugin, TransformPropagationSet};
pub use types::{
    ButtonState, Cell, Color, Frame, InputEvent, InputState, Key, KeyCode, KeyboardEvent,
    KeyboardModifiers, Layer, OutputFrame, Rect, Size, TerminalSize,
};
pub use world::{World, WorldError};

#[cfg(test)]
mod tests;
