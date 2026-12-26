//! Character-based rendering for the Clione game engine.
//!
//! [`DefaultRenderPlugin`] draws every entity that has a sprite component and a
//! transform into the [`OutputFrame`](clione_core::OutputFrame), as seen by every
//! active [`Camera`]:
//!
//! - [`Sprite`] shows a shared [`ImageSource`]: an [`Image`] or an [`ImageAtlas`].
//! - [`TextSprite`] shows a single line of text.
//! - [`CellsSprite`] owns its cells.
//! - [`PixelCanvas`] shows pixels, two in each cell.
//!
//! This crate does not write to the terminal; `clione_terminal` displays the frame.
//!
//! Only the translation of an entity affects drawing. Rotation and scale do not
//! change sprites, although they do affect the positions of child entities.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod camera;
mod image;
mod plugin;
mod render_systems;
mod resize;
mod sprite;

#[cfg(test)]
mod tests;

pub use camera::Camera;
pub use image::{Image, ImageAtlas, ImageSource};
pub use plugin::{DefaultRenderPlugin, RenderFrameClearSet, RenderSpritesSet};
pub use render_systems::{clear_output_frame, render_sprite};
pub use resize::FrameResizePlugin;
pub use sprite::{CellsSprite, PixelCanvas, RenderableSprite, Sprite, TextSprite};
