use std::{error::Error, fmt, fs, io, path::Path};

use clione_core::{Cell, Color, Size};
use clione_render::{Image, ImageAtlas, ImageSource};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
enum ImageSourceData {
    Single(ImageData),
    Atlas(ImageAtlasData),
}

#[derive(Serialize, Deserialize)]
struct ImageData {
    size: SizeData,
    cells: Vec<CellData>,
}

#[derive(Serialize, Deserialize)]
struct ImageAtlasData {
    index: usize,
    size: SizeData,
    cells: Vec<CellData>,
}

#[derive(Serialize, Deserialize)]
struct SizeData {
    width: u16,
    height: u16,
}

#[derive(Serialize, Deserialize)]
struct CellData {
    glyph: Option<char>,
    foreground: ColorData,
    background: ColorData,
}

#[derive(Serialize, Deserialize)]
enum ColorData {
    Default,
    Indexed(u8),
    Rgb { r: u8, g: u8, b: u8 },
    Transparent,
}

impl From<Size> for SizeData {
    fn from(size: Size) -> Self {
        Self {
            width: size.width,
            height: size.height,
        }
    }
}

impl From<SizeData> for Size {
    fn from(size: SizeData) -> Self {
        Self::new(size.width, size.height)
    }
}

impl From<Color> for ColorData {
    fn from(color: Color) -> Self {
        match color {
            Color::Default => Self::Default,
            Color::Indexed(index) => Self::Indexed(index),
            Color::Rgb { r, g, b } => Self::Rgb { r, g, b },
            Color::Transparent => Self::Transparent,
        }
    }
}

impl From<ColorData> for Color {
    fn from(color: ColorData) -> Self {
        match color {
            ColorData::Default => Self::Default,
            ColorData::Indexed(index) => Self::Indexed(index),
            ColorData::Rgb { r, g, b } => Self::Rgb { r, g, b },
            ColorData::Transparent => Self::Transparent,
        }
    }
}

impl From<Cell> for CellData {
    fn from(cell: Cell) -> Self {
        Self {
            glyph: cell.glyph,
            foreground: cell.foreground.into(),
            background: cell.background.into(),
        }
    }
}

impl From<CellData> for Cell {
    fn from(cell: CellData) -> Self {
        Self {
            glyph: cell.glyph,
            foreground: cell.foreground.into(),
            background: cell.background.into(),
        }
    }
}

impl From<&ImageSource> for ImageSourceData {
    fn from(source: &ImageSource) -> Self {
        match source {
            ImageSource::Single(image) => Self::Single(ImageData {
                size: image.size.into(),
                cells: image.cells.iter().copied().map(Into::into).collect(),
            }),
            ImageSource::Atlas(atlas) => Self::Atlas(ImageAtlasData {
                index: atlas.index,
                size: atlas.size.into(),
                cells: atlas.cells.iter().copied().map(Into::into).collect(),
            }),
        }
    }
}

impl From<ImageSourceData> for ImageSource {
    fn from(source: ImageSourceData) -> Self {
        match source {
            ImageSourceData::Single(image) => Self::Single(Image {
                size: image.size.into(),
                cells: image.cells.into_iter().map(Into::into).collect(),
            }),
            ImageSourceData::Atlas(atlas) => Self::Atlas(ImageAtlas {
                index: atlas.index,
                size: atlas.size.into(),
                cells: atlas.cells.into_iter().map(Into::into).collect(),
            }),
        }
    }
}

/// Errors returned when reading or writing an image source file.
#[derive(Debug)]
pub enum ImageSourceFileError {
    /// An error occurred while accessing the file.
    Io(io::Error),
    /// RON serialization failed.
    Serialize(ron::Error),
    /// RON deserialization failed.
    Deserialize(ron::error::SpannedError),
}

impl fmt::Display for ImageSourceFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "image source file error: {error}"),
            Self::Serialize(error) => {
                write!(formatter, "image source RON serialization error: {error}")
            }
            Self::Deserialize(error) => {
                write!(formatter, "image source RON deserialization error: {error}")
            }
        }
    }
}

impl Error for ImageSourceFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Serialize(error) => Some(error),
            Self::Deserialize(error) => Some(error),
        }
    }
}

/// Serializes an image source as a RON string.
pub fn to_ron(source: &ImageSource) -> Result<String, ron::Error> {
    ron::ser::to_string_pretty(
        &ImageSourceData::from(source),
        ron::ser::PrettyConfig::default(),
    )
}

/// Deserializes an image source from a RON string.
pub fn from_ron(ron: &str) -> Result<ImageSource, ron::error::SpannedError> {
    ron::from_str::<ImageSourceData>(ron).map(Into::into)
}

/// Saves an image source to a RON file.
pub fn save_ron(path: impl AsRef<Path>, source: &ImageSource) -> Result<(), ImageSourceFileError> {
    let ron = to_ron(source).map_err(ImageSourceFileError::Serialize)?;
    fs::write(path, ron).map_err(ImageSourceFileError::Io)
}

/// Reads an image source from a RON file.
pub fn load_ron(path: impl AsRef<Path>) -> Result<ImageSource, ImageSourceFileError> {
    let ron = fs::read_to_string(path).map_err(ImageSourceFileError::Io)?;
    from_ron(&ron).map_err(ImageSourceFileError::Deserialize)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colored_cell() -> Cell {
        Cell::new('界')
            .foreground(Color::Rgb {
                r: 12,
                g: 34,
                b: 56,
            })
            .background(Color::Indexed(123))
    }

    #[test]
    fn round_trips_single_image_including_transparent_cells() {
        let source = ImageSource::Single(Image {
            size: Size::new(2, 1),
            cells: vec![colored_cell(), Cell::transparent()],
        });

        let decoded = from_ron(&to_ron(&source).unwrap()).unwrap();

        let ImageSource::Single(decoded) = decoded else {
            panic!("expected a single image");
        };
        assert_eq!(decoded.size, Size::new(2, 1));
        assert_eq!(decoded.cells, vec![colored_cell(), Cell::transparent()]);
    }

    #[test]
    fn round_trips_image_atlas_and_current_index() {
        let source = ImageSource::Atlas(ImageAtlas::new(
            1,
            Size::new(1, 1),
            vec![Cell::new('A'), Cell::transparent()],
        ));

        let decoded = from_ron(&to_ron(&source).unwrap()).unwrap();

        let ImageSource::Atlas(decoded) = decoded else {
            panic!("expected an image atlas");
        };
        assert_eq!(decoded.index, 1);
        assert_eq!(decoded.size, Size::new(1, 1));
        assert_eq!(decoded.cells, vec![Cell::new('A'), Cell::transparent()]);
    }

    #[test]
    fn rejects_invalid_ron() {
        assert!(from_ron("not an image source").is_err());
    }

    #[test]
    fn saves_and_loads_a_ron_file() {
        let path =
            std::env::temp_dir().join(format!("clione-image-source-{}.ron", std::process::id()));
        let source = ImageSource::Single(Image {
            size: Size::new(1, 1),
            cells: vec![colored_cell()],
        });

        save_ron(&path, &source).unwrap();
        let loaded = load_ron(&path).unwrap();
        fs::remove_file(path).unwrap();

        let ImageSource::Single(loaded) = loaded else {
            panic!("expected a single image");
        };
        assert_eq!(loaded.size, Size::new(1, 1));
        assert_eq!(loaded.cells, vec![colored_cell()]);
    }
}
