//! A rendering library for the Clione game engine.
//! it provides basic rendering capabilities for terminal-based games, including support for images, sprites, and cameras.

#![warn(missing_docs)]

mod camera;
mod image;
mod plugin;
mod render_systems;
mod sprite;

#[cfg(test)]
mod tests;

pub use camera::Camera;
pub use image::{Image, ImageAtlas, ImageSource};
pub use plugin::{DefaultRenderPlugin, RenderFrameClearSet, RenderSpritesSet};
pub use render_systems::{clear_output_frame, render_sprite};
pub use sprite::{CellsSprite, RenderableSprite, Sprite, TextSprite};
