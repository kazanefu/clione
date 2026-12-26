//! Command-line arguments and preparation of the edited file.

use std::path::PathBuf;

use clione::Size;

use crate::file;

const DEFAULT_WIDTH: u16 = 32;
const DEFAULT_HEIGHT: u16 = 16;
const DEFAULT_FRAME_WIDTH: u16 = 80;
/// Limits the frame height that is derived from the image.
const AUTO_FRAME_MAX_HEIGHT: u16 = 24;
const MIN_FRAME_HEIGHT: u16 = 6;
const MAX_IMAGE_CELLS: usize = 65_536;
const MAX_FRAME_CELLS: usize = 131_072;

pub(crate) struct Arguments {
    pub(crate) path: PathBuf,
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) frame_width: Option<u16>,
    pub(crate) frame_height: Option<u16>,
}

/// Loads a file, or creates and saves a transparent image if it does not exist.
pub(crate) fn open_or_create(
    path: &std::path::Path,
    width: u16,
    height: u16,
) -> Result<clione::ImageSource, String> {
    if path.exists() {
        return file::load_source(path)
            .map_err(|error| format!("Failed to load {}: {error}", path.display()));
    }

    let size = Size::new(width, height);
    let source = clione::ImageSource::Single(clione::Image {
        size,
        cells: vec![
            clione::Cell::transparent();
            usize::from(size.width) * usize::from(size.height)
        ],
    });
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create directory {}: {error}", parent.display()))?;
    }
    file::save_source(path, &source)
        .map_err(|error| format!("Failed to create {}: {error}", path.display()))?;
    Ok(source)
}

/// Parses the arguments, returning `None` when help was requested.
pub(crate) fn parse_arguments(
    arguments: impl IntoIterator<Item = String>,
) -> Result<Option<Arguments>, String> {
    let mut path = None;
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut frame_width = None;
    let mut frame_height = None;
    let mut arguments = arguments.into_iter();

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" => return Ok(None),
            "--width" => width = parse_dimension("--width", arguments.next())?,
            "--height" | "--hight" => height = parse_dimension("--height", arguments.next())?,
            "--frame-width" => {
                frame_width = Some(parse_dimension("--frame-width", arguments.next())?)
            }
            "--frame-height" => {
                frame_height = Some(parse_dimension("--frame-height", arguments.next())?)
            }
            _ if argument.starts_with('-') => {
                return Err(format!("unknown option: {argument}"));
            }
            _ if path.is_none() => path = Some(PathBuf::from(argument)),
            _ => return Err(format!("unexpected argument: {argument}")),
        }
    }

    let Some(path) = path else {
        return Err("an output .climage file path is required".to_owned());
    };
    let path = file::normalize_path(path)?;
    let area = usize::from(width) * usize::from(height);
    if area > MAX_IMAGE_CELLS {
        return Err(format!(
            "image area must not exceed {MAX_IMAGE_CELLS} cells"
        ));
    }

    Ok(Some(Arguments {
        path,
        width,
        height,
        frame_width,
        frame_height,
    }))
}

fn parse_dimension(option: &str, value: Option<String>) -> Result<u16, String> {
    let value = value.ok_or_else(|| format!("{option} requires a positive integer"))?;
    let dimension = value
        .parse::<u16>()
        .map_err(|_| format!("{option} must be an integer between 1 and 65535"))?;
    if dimension == 0 {
        return Err(format!("{option} must be greater than zero"));
    }
    Ok(dimension)
}

/// Validates the image size and determines the size of the editor frame.
pub(crate) fn frame_size(
    image_size: Size,
    frame_width: Option<u16>,
    frame_height: Option<u16>,
) -> Result<Size, String> {
    if image_size.width == 0 || image_size.height == 0 {
        return Err("image dimensions must be greater than zero".to_owned());
    }
    let image_area = usize::from(image_size.width) * usize::from(image_size.height);
    if image_area > MAX_IMAGE_CELLS {
        return Err(format!(
            "image area must not exceed {MAX_IMAGE_CELLS} cells"
        ));
    }
    let frame_size = Size::new(
        frame_width.unwrap_or(DEFAULT_FRAME_WIDTH),
        frame_height.unwrap_or_else(|| {
            image_size
                .height
                .saturating_add(5)
                .min(AUTO_FRAME_MAX_HEIGHT)
        }),
    );
    if frame_size.height < MIN_FRAME_HEIGHT {
        return Err(format!(
            "frame height must be at least {MIN_FRAME_HEIGHT} cells"
        ));
    }
    if usize::from(frame_size.width) * usize::from(frame_size.height) > MAX_FRAME_CELLS {
        return Err(format!(
            "editor frame must not exceed {MAX_FRAME_CELLS} cells"
        ));
    }
    Ok(frame_size)
}

pub(crate) fn usage() -> &'static str {
    "Usage: clione-aa-editor <file.climage> [--width N] [--height N] [--frame-width N] [--frame-height N]\n\
     Use .climage for RON or .bclimg for binary; existing files keep their dimensions.\n\
     Frame defaults to 80 columns and an image-fitted height (up to 24); frame area is limited to 131072 cells.\n\
     New files default to 32x16. Use the in-editor `format ron|binary` command to switch formats.\n\
     --hight is accepted as an alias for --height."
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn strings(arguments: &[&str]) -> Vec<String> {
        arguments.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn parses_dimensions_and_appends_climage_extension() {
        let arguments = parse_arguments(strings(&["hero", "--width", "10", "--hight", "5"]))
            .unwrap()
            .unwrap();
        assert_eq!(arguments.path, Path::new("hero.climage"));
        assert_eq!(arguments.width, 10);
        assert_eq!(arguments.height, 5);
        assert_eq!(arguments.frame_width, None);
        assert_eq!(arguments.frame_height, None);
    }

    #[test]
    fn parses_custom_frame_dimensions() {
        let arguments = parse_arguments(strings(&[
            "hero.climage",
            "--frame-width",
            "100",
            "--frame-height",
            "30",
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(arguments.frame_width, Some(100));
        assert_eq!(arguments.frame_height, Some(30));
    }

    #[test]
    fn accepts_the_binary_image_extension() {
        let arguments = parse_arguments(strings(&["hero.bclimg"])).unwrap().unwrap();
        assert_eq!(arguments.path, PathBuf::from("hero.bclimg"));
    }

    #[test]
    fn rejects_zero_dimensions_and_unknown_options() {
        assert!(parse_arguments(strings(&["hero.climage", "--width", "0"])).is_err());
        assert!(parse_arguments(strings(&["hero.climage", "--unknown"])).is_err());
        assert!(parse_arguments(strings(&["hero.ron"])).is_err());
    }

    #[test]
    fn frame_size_uses_defaults_or_custom_dimensions() {
        assert_eq!(
            frame_size(Size::new(10, 3), None, None).unwrap(),
            Size::new(80, 8)
        );
        assert_eq!(
            frame_size(Size::new(100, 100), None, None).unwrap(),
            Size::new(80, 24)
        );
        assert_eq!(
            frame_size(Size::new(100, 100), Some(100), Some(30)).unwrap(),
            Size::new(100, 30)
        );
        assert!(frame_size(Size::new(10, 3), Some(80), Some(5)).is_err());
        assert!(frame_size(Size::new(0, 3), None, None).is_err());
        assert!(frame_size(Size::new(10, 3), Some(65_535), Some(24)).is_err());
    }

    #[test]
    fn creates_missing_files_with_requested_dimensions() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "clione-aa-editor-create-{}-{nonce}",
            std::process::id(),
        ));
        let path = directory.join("nested").join("player.climage");

        let source = open_or_create(&path, 4, 3).unwrap();
        let loaded = file::load_source(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory.join("nested")).unwrap();
        std::fs::remove_dir(directory).unwrap();

        assert_eq!(source.size(), Size::new(4, 3));
        assert_eq!(loaded.size(), Size::new(4, 3));
    }

    #[test]
    fn creates_missing_binary_files() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "clione-aa-editor-create-{}-{nonce}.bclimg",
            std::process::id(),
        ));

        let source = open_or_create(&path, 4, 3).unwrap();
        let loaded = clione_image::load_binary(&path).unwrap();
        std::fs::remove_file(path).unwrap();

        assert_eq!(source.size(), Size::new(4, 3));
        assert_eq!(loaded.size(), Size::new(4, 3));
    }
}
