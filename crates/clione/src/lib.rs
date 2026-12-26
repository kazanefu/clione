//! Clione, an ECS-based game engine for the terminal.
//!
//! This crate combines the individual engine crates. Most games import the
//! [`prelude`] and add the [`DefaultPlugin`]:
//!
//! ```no_run
//! use clione::prelude::*;
//!
//! let mut app = App::new();
//! app.add_plugins(DefaultPlugin {
//!     output_frame_size: Size::new(80, 24),
//! });
//! app.run();
//! ```
//!
//! The engine crates are re-exported for items that are not in the prelude:
//!
//! | Crate | Purpose |
//! |---|---|
//! | [`clione_core`] | App, ECS, schedule, time, math, and transforms |
//! | [`clione_input`] | Keyboard and text input state |
//! | [`clione_render`] | Cameras, sprites, and images |
//! | [`clione_terminal`] | Terminal input and output |
//! | [`clione_collision`] | Collision detection |
//! | [`clione_image`] | Loading and saving images |
//!
//! Audio is provided by the separate `clione_audio` crate.
//!
//! # Features
//!
//! - `parallel`: checks collisions on several threads. Disabled by default.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod plugins;

pub use plugins::DefaultPlugin;

pub use clione_collision;
pub use clione_core;
pub use clione_core::{
    Added, Affine2, App, AppExit, Assets, ButtonState, Cell, Changed, Color, Commands, Entity,
    Events, FixedTime, Frame, GlobalTransform, Handle, InputEvent, InputState, IntoScheduleTarget,
    Key, KeyCode, KeyboardEvent, KeyboardModifiers, Layer, Mat2, MessageReader, MessageWriter,
    Messages, OnEnter, OnEvent, OnExit, OnMessage, OutputFrame, ParamSystem, Plugin, Query, Query2,
    QueryMut, QueryMutIter, QueryMutSpec, QuerySpec, ReadOnlySystem, Rect, Schedule, ScheduleError,
    ScheduleStage, ScheduleTarget, Size, State, System, SystemContext, SystemId, SystemSet,
    TerminalSize, Time, Transform, TransformPropagationSet, Vec2, Vec2i, VirtualTime, With,
    Without, World, WorldError, init_state,
};
pub use clione_input;
pub use clione_input::{
    InputMode, InputPlugin, InputProcessingSet, InputResetSet, InputSettings, KeyCodeSupport,
    KeyIdentifier, KeyboardInput, TerminalCapabilities, TextInput,
};
pub use clione_render;
pub use clione_render::{
    CellsSprite, DefaultRenderPlugin, Image, ImageAtlas, ImageSource, RenderFrameClearSet,
    RenderSpritesSet, Sprite, TextSprite,
};
pub use clione_terminal;
pub use clione_terminal::{
    TerminalInput, TerminalInputPlugin, TerminalInputSet, TerminalRenderPlugin, TerminalRenderSet,
    TerminalRenderer,
};

pub use clione_image;
pub use clione_image::{ImageSourceFileError, from_ron, load_ron, save_ron, to_ron};

/// The types used by most games, meant to be imported with `use clione::prelude::*`.
///
/// It does not contain [`Camera`](crate::clione_render::Camera), the collision types,
/// or the binary image functions.
pub mod prelude {
    pub use crate::{
        Added, Affine2, App, AppExit, Assets, ButtonState, Cell, CellsSprite, Changed, Color,
        Commands, DefaultPlugin, Entity, Events, FixedTime, Frame, GlobalTransform, Handle, Image,
        ImageAtlas, ImageSource, ImageSourceFileError, InputEvent, InputMode, InputPlugin,
        InputProcessingSet, InputResetSet, InputSettings, InputState, IntoScheduleTarget, Key,
        KeyCode, KeyCodeSupport, KeyboardEvent, KeyboardInput, KeyboardModifiers, Layer, Mat2,
        MessageReader, MessageWriter, Messages, OnEnter, OnEvent, OnExit, OnMessage, OutputFrame,
        ParamSystem, Plugin, Query, Query2, QueryMut, QueryMutIter, QueryMutSpec, QuerySpec,
        ReadOnlySystem, Rect, RenderFrameClearSet, RenderSpritesSet, Schedule, ScheduleError,
        ScheduleStage, Size, Sprite, State, System, SystemContext, SystemId, SystemSet,
        TerminalCapabilities, TerminalInput, TerminalInputPlugin, TerminalInputSet,
        TerminalRenderPlugin, TerminalRenderSet, TerminalRenderer, TerminalSize, TextInput,
        TextSprite, Time, Transform, TransformPropagationSet, Vec2, Vec2i, VirtualTime, With,
        Without, World, WorldError, init_state,
    };
}
