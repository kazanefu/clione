//! Loading and saving of Clione [`ImageSource`](clione_render::ImageSource) values.
//!
//! Two lossless formats are supported:
//!
//! | Format | Usual extension | Functions |
//! |---|---|---|
//! | RON, readable text | `.climage` | [`load_ron`], [`save_ron`], [`from_ron`], [`to_ron`] |
//! | Compact binary | `.bclimg` | [`load_binary`], [`save_binary`], [`from_binary`], [`to_binary`] |
//!
//! The functions do not check file extensions.

#![warn(missing_docs)]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

/// The functions and error types of this crate, which are also exported at the root.
pub mod serialize;

pub use serialize::{
    ImageSourceBinaryError, ImageSourceFileError, from_binary, from_ron, load_binary, load_ron,
    save_binary, save_ron, to_binary, to_ron,
};
