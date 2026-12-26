//! Audio playback for the Clione game engine.
//!
//! [`AudioPlugin`] opens the default output device and plays every entity that
//! has an [`AudioPlayer`] component. Short fire-and-forget sounds can be played
//! by sending a [`PlaySound`] message instead.
//!
//! See [`AudioSource`] for the supported formats and [`AudioOutput`] for running
//! without an output device.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod output;
mod player;
mod plugin;
mod source;
mod stream;

#[cfg(test)]
mod tests;

pub use output::{AudioOutput, AudioSettings};
pub use player::{AudioFinished, AudioPlayer, FinishAction, PlaySound};
pub use plugin::{AudioPlugin, AudioSet};
pub use source::{AudioError, AudioSource};
