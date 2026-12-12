#![warn(missing_docs)]

//! RON and binary serialization and file I/O for Clione image sources.

/// RON and binary serialization and deserialization helpers for image sources.
pub mod serialize;

pub use serialize::{
    ImageSourceBinaryError, ImageSourceFileError, from_binary, from_ron, load_binary, load_ron,
    save_binary, save_ron, to_binary, to_ron,
};
