//! Public facade for the Clione terminal game engine.

#![warn(missing_docs)]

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

/// Commonly used Clione types.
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
