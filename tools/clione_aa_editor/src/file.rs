//! File formats, selected by file extension.

use std::path::{Path, PathBuf};

use clione::ImageSource;
use clione_image::{load_binary, load_ron, save_binary, save_ron};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageFormat {
    Ron,
    Binary,
}

impl ImageFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Ron => "climage",
            Self::Binary => "bclimg",
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Ron => "RON",
            Self::Binary => "binary",
        }
    }
}

/// Adds the default extension if there is none and rejects unknown ones.
pub(crate) fn normalize_path(mut path: PathBuf) -> Result<PathBuf, String> {
    match path.extension().and_then(|extension| extension.to_str()) {
        None => {
            path.set_extension(ImageFormat::Ron.extension());
        }
        Some(extension) if format_from_extension(extension).is_some() => {}
        Some(_) => return Err("output file must use the .climage or .bclimg extension".to_owned()),
    }
    Ok(path)
}

pub(crate) fn format_for_path(path: &Path) -> Result<ImageFormat, String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .and_then(format_from_extension)
        .ok_or_else(|| "output file must use the .climage or .bclimg extension".to_owned())
}

pub(crate) fn path_with_format(path: &Path, format: ImageFormat) -> PathBuf {
    path.with_extension(format.extension())
}

pub(crate) fn load_source(path: &Path) -> Result<ImageSource, String> {
    match format_for_path(path)? {
        ImageFormat::Ron => load_ron(path).map_err(|error| error.to_string()),
        ImageFormat::Binary => load_binary(path).map_err(|error| error.to_string()),
    }
}

pub(crate) fn save_source(path: &Path, source: &ImageSource) -> Result<(), String> {
    match format_for_path(path)? {
        ImageFormat::Ron => save_ron(path, source).map_err(|error| error.to_string()),
        ImageFormat::Binary => save_binary(path, source).map_err(|error| error.to_string()),
    }
}

fn format_from_extension(extension: &str) -> Option<ImageFormat> {
    if extension.eq_ignore_ascii_case("climage") {
        Some(ImageFormat::Ron)
    } else if extension.eq_ignore_ascii_case("bclimg") {
        Some(ImageFormat::Binary)
    } else {
        None
    }
}
