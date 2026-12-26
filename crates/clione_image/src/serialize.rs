use std::{error::Error, fmt, fs, io, path::Path};

use clione_core::{Cell, Color, Size};
use clione_render::{Image, ImageAtlas, ImageSource};
use serde::{Deserialize, Serialize};

/// The signature at the start of every binary file.
const BINARY_MAGIC: &[u8; 8] = b"CLIONIMG";
const BINARY_VERSION: u8 = 1;

/// The serialized form of [`ImageSource`].
///
/// These types keep the file format independent of the engine types.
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

/// Errors returned when loading or saving an image source file.
#[derive(Debug)]
pub enum ImageSourceFileError {
    /// The file could not be read or written.
    Io(io::Error),
    /// The image could not be converted to RON.
    Serialize(ron::Error),
    /// The file is not a valid RON image. The error contains the position.
    Deserialize(ron::error::SpannedError),
    /// The image could not be converted to the binary format.
    BinarySerialize(ImageSourceBinaryError),
    /// The file is not a valid binary image.
    BinaryDeserialize(ImageSourceBinaryError),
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
            Self::BinarySerialize(error) => {
                write!(
                    formatter,
                    "image source binary serialization error: {error}"
                )
            }
            Self::BinaryDeserialize(error) => {
                write!(
                    formatter,
                    "image source binary deserialization error: {error}"
                )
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
            Self::BinarySerialize(error) | Self::BinaryDeserialize(error) => Some(error),
        }
    }
}

/// Errors returned when encoding or decoding the Clione binary image format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSourceBinaryError {
    /// The file does not begin with the Clione binary image signature.
    InvalidMagic,
    /// The binary format version is not supported.
    UnsupportedVersion(u8),
    /// The image source type tag is not recognized.
    InvalidSourceKind(u8),
    /// A serialized color tag is not recognized.
    InvalidColorTag(u8),
    /// A glyph contains an invalid Unicode scalar value.
    InvalidGlyph(u32),
    /// A run has a zero length or exceeds the declared cell count.
    InvalidRunLength,
    /// A serialized count cannot be represented by this platform.
    CountOverflow,
    /// The binary data ended before the image source was complete.
    UnexpectedEnd,
    /// The binary data contains bytes after the final cell run.
    TrailingData,
    /// Memory allocation for the encoded or decoded image failed.
    AllocationFailed,
}

impl fmt::Display for ImageSourceBinaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => formatter.write_str("invalid binary image signature"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported binary image version {version}")
            }
            Self::InvalidSourceKind(kind) => {
                write!(formatter, "invalid image source type tag {kind}")
            }
            Self::InvalidColorTag(tag) => write!(formatter, "invalid color tag {tag}"),
            Self::InvalidGlyph(glyph) => write!(formatter, "invalid Unicode glyph value {glyph}"),
            Self::InvalidRunLength => formatter.write_str("invalid cell run length"),
            Self::CountOverflow => {
                formatter.write_str("binary image cell count does not fit this platform")
            }
            Self::UnexpectedEnd => formatter.write_str("binary image data ended unexpectedly"),
            Self::TrailingData => formatter.write_str("binary image contains trailing data"),
            Self::AllocationFailed => {
                formatter.write_str("memory allocation for binary image data failed")
            }
        }
    }
}

impl Error for ImageSourceBinaryError {}

/// Converts an image source to a RON string.
///
/// ```
/// use clione_image::{from_ron, to_ron};
/// use clione_render::{Image, ImageSource};
///
/// let source = ImageSource::Single(Image::from_raw_text("Hi!"));
/// let ron = to_ron(&source).unwrap();
/// assert_eq!(from_ron(&ron).unwrap().cells(), source.cells());
/// ```
pub fn to_ron(source: &ImageSource) -> Result<String, ron::Error> {
    ron::ser::to_string_pretty(
        &ImageSourceData::from(source),
        ron::ser::PrettyConfig::default(),
    )
}

/// Reads an image source from a RON string.
///
/// This also accepts data embedded with `include_str!`. The number of cells is
/// not checked against the image size.
pub fn from_ron(ron: &str) -> Result<ImageSource, ron::error::SpannedError> {
    ron::from_str::<ImageSourceData>(ron).map(Into::into)
}

/// Saves an image source as a RON file, replacing an existing file.
pub fn save_ron(path: impl AsRef<Path>, source: &ImageSource) -> Result<(), ImageSourceFileError> {
    let ron = to_ron(source).map_err(ImageSourceFileError::Serialize)?;
    fs::write(path, ron).map_err(ImageSourceFileError::Io)
}

/// Loads an image source from a RON file.
pub fn load_ron(path: impl AsRef<Path>) -> Result<ImageSource, ImageSourceFileError> {
    let ron = fs::read_to_string(path).map_err(ImageSourceFileError::Io)?;
    from_ron(&ron).map_err(ImageSourceFileError::Deserialize)
}

/// Converts an image source to the versioned binary format.
///
/// Consecutive identical cells are stored once with a repeat count.
///
/// ```
/// use clione_image::{from_binary, to_binary};
/// use clione_render::{Image, ImageSource};
///
/// let source = ImageSource::Single(Image::from_raw_text("Hi!"));
/// let binary = to_binary(&source).unwrap();
/// assert_eq!(from_binary(&binary).unwrap().cells(), source.cells());
/// ```
pub fn to_binary(source: &ImageSource) -> Result<Vec<u8>, ImageSourceBinaryError> {
    let (kind, size, index, cells) = match source {
        ImageSource::Single(image) => (0, image.size, 0, image.cells.as_slice()),
        ImageSource::Atlas(atlas) => (1, atlas.size, atlas.index, atlas.cells.as_slice()),
    };
    let cell_count =
        u64::try_from(cells.len()).map_err(|_| ImageSourceBinaryError::CountOverflow)?;
    let mut output = Vec::new();
    append(&mut output, BINARY_MAGIC)?;
    append(&mut output, &[BINARY_VERSION, kind])?;
    append(&mut output, &size.width.to_le_bytes())?;
    append(&mut output, &size.height.to_le_bytes())?;
    append(&mut output, &cell_count.to_le_bytes())?;
    if kind == 1 {
        let index = u64::try_from(index).map_err(|_| ImageSourceBinaryError::CountOverflow)?;
        append(&mut output, &index.to_le_bytes())?;
    }

    let mut start = 0;
    while start < cells.len() {
        let mut end = start + 1;
        while end < cells.len() && cells[end] == cells[start] {
            end += 1;
        }
        let run_length =
            u64::try_from(end - start).map_err(|_| ImageSourceBinaryError::CountOverflow)?;
        let mut encoded_run = [0; 20];
        encoded_run[..8].copy_from_slice(&run_length.to_le_bytes());
        let cell_length = encode_cell(cells[start], &mut encoded_run[8..]);
        append(&mut output, &encoded_run[..8 + cell_length])?;
        start = end;
    }
    Ok(output)
}

/// Reads an image source from the binary format.
///
/// This also accepts data embedded with `include_bytes!`. The number of cells
/// is not checked against the image size.
pub fn from_binary(binary: &[u8]) -> Result<ImageSource, ImageSourceBinaryError> {
    let mut reader = BinaryReader::new(binary);
    if reader.read_array::<8>()? != *BINARY_MAGIC {
        return Err(ImageSourceBinaryError::InvalidMagic);
    }
    let version = reader.read_u8()?;
    if version != BINARY_VERSION {
        return Err(ImageSourceBinaryError::UnsupportedVersion(version));
    }
    let kind = reader.read_u8()?;
    if kind > 1 {
        return Err(ImageSourceBinaryError::InvalidSourceKind(kind));
    }
    let size = Size::new(reader.read_u16()?, reader.read_u16()?);
    let cell_count =
        usize::try_from(reader.read_u64()?).map_err(|_| ImageSourceBinaryError::CountOverflow)?;
    let index = if kind == 1 {
        Some(
            usize::try_from(reader.read_u64()?)
                .map_err(|_| ImageSourceBinaryError::CountOverflow)?,
        )
    } else {
        None
    };

    let mut cells = Vec::new();
    cells
        .try_reserve_exact(cell_count)
        .map_err(|_| ImageSourceBinaryError::AllocationFailed)?;
    while cells.len() < cell_count {
        let run_length = usize::try_from(reader.read_u64()?)
            .map_err(|_| ImageSourceBinaryError::CountOverflow)?;
        let remaining = cell_count - cells.len();
        if run_length == 0 || run_length > remaining {
            return Err(ImageSourceBinaryError::InvalidRunLength);
        }
        let cell = reader.read_cell()?;
        cells.resize(cells.len() + run_length, cell);
    }
    if !reader.is_empty() {
        return Err(ImageSourceBinaryError::TrailingData);
    }

    match (kind, index) {
        (0, None) => Ok(ImageSource::Single(Image { size, cells })),
        (1, Some(index)) => Ok(ImageSource::Atlas(ImageAtlas { index, size, cells })),
        _ => unreachable!("source kind was validated"),
    }
}

/// Saves an image source as a binary file, replacing an existing file.
pub fn save_binary(
    path: impl AsRef<Path>,
    source: &ImageSource,
) -> Result<(), ImageSourceFileError> {
    let binary = to_binary(source).map_err(ImageSourceFileError::BinarySerialize)?;
    fs::write(path, binary).map_err(ImageSourceFileError::Io)
}

/// Loads an image source from a binary file.
pub fn load_binary(path: impl AsRef<Path>) -> Result<ImageSource, ImageSourceFileError> {
    let binary = fs::read(path).map_err(ImageSourceFileError::Io)?;
    from_binary(&binary).map_err(ImageSourceFileError::BinaryDeserialize)
}

/// Appends bytes, reporting a failed allocation instead of aborting.
fn append(output: &mut Vec<u8>, bytes: &[u8]) -> Result<(), ImageSourceBinaryError> {
    output
        .try_reserve(bytes.len())
        .map_err(|_| ImageSourceBinaryError::AllocationFailed)?;
    output.extend_from_slice(bytes);
    Ok(())
}

/// Encodes a cell into at most 12 bytes and returns the encoded length.
fn encode_cell(cell: Cell, output: &mut [u8]) -> usize {
    let glyph = cell.glyph.map(u32::from).unwrap_or(u32::MAX);
    output[..4].copy_from_slice(&glyph.to_le_bytes());
    let foreground_length = encode_color(cell.foreground, &mut output[4..]);
    let background_offset = 4 + foreground_length;
    let background_length = encode_color(cell.background, &mut output[background_offset..]);
    background_offset + background_length
}

/// Encodes a color into at most 4 bytes and returns the encoded length.
fn encode_color(color: Color, output: &mut [u8]) -> usize {
    match color {
        Color::Default => {
            output[0] = 0;
            1
        }
        Color::Indexed(index) => {
            output[..2].copy_from_slice(&[1, index]);
            2
        }
        Color::Rgb { r, g, b } => {
            output[..4].copy_from_slice(&[2, r, g, b]);
            4
        }
        Color::Transparent => {
            output[0] = 3;
            1
        }
    }
}

/// Reads little-endian values without going past the end of the data.
struct BinaryReader<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> BinaryReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ImageSourceBinaryError> {
        let mut bytes = [0; N];
        bytes.copy_from_slice(self.read_exact(N)?);
        Ok(bytes)
    }

    fn read_exact(&mut self, length: usize) -> Result<&'a [u8], ImageSourceBinaryError> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or(ImageSourceBinaryError::UnexpectedEnd)?;
        let bytes = self
            .data
            .get(self.offset..end)
            .ok_or(ImageSourceBinaryError::UnexpectedEnd)?;
        self.offset = end;
        Ok(bytes)
    }

    fn read_u8(&mut self) -> Result<u8, ImageSourceBinaryError> {
        Ok(self.read_array::<1>()?[0])
    }

    fn read_u16(&mut self) -> Result<u16, ImageSourceBinaryError> {
        Ok(u16::from_le_bytes(self.read_array()?))
    }

    fn read_u32(&mut self) -> Result<u32, ImageSourceBinaryError> {
        Ok(u32::from_le_bytes(self.read_array()?))
    }

    fn read_u64(&mut self) -> Result<u64, ImageSourceBinaryError> {
        Ok(u64::from_le_bytes(self.read_array()?))
    }

    fn read_color(&mut self) -> Result<Color, ImageSourceBinaryError> {
        match self.read_u8()? {
            0 => Ok(Color::Default),
            1 => Ok(Color::Indexed(self.read_u8()?)),
            2 => Ok(Color::Rgb {
                r: self.read_u8()?,
                g: self.read_u8()?,
                b: self.read_u8()?,
            }),
            3 => Ok(Color::Transparent),
            tag => Err(ImageSourceBinaryError::InvalidColorTag(tag)),
        }
    }

    fn read_cell(&mut self) -> Result<Cell, ImageSourceBinaryError> {
        let encoded_glyph = self.read_u32()?;
        let glyph = if encoded_glyph == u32::MAX {
            None
        } else {
            Some(
                char::from_u32(encoded_glyph)
                    .ok_or(ImageSourceBinaryError::InvalidGlyph(encoded_glyph))?,
            )
        };
        Ok(Cell {
            glyph,
            foreground: self.read_color()?,
            background: self.read_color()?,
        })
    }

    fn is_empty(&self) -> bool {
        self.offset == self.data.len()
    }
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

    fn assert_sources_equal(actual: ImageSource, expected: ImageSource) {
        match (actual, expected) {
            (ImageSource::Single(actual), ImageSource::Single(expected)) => {
                assert_eq!(actual.size, expected.size);
                assert_eq!(actual.cells, expected.cells);
            }
            (ImageSource::Atlas(actual), ImageSource::Atlas(expected)) => {
                assert_eq!(actual.index, expected.index);
                assert_eq!(actual.size, expected.size);
                assert_eq!(actual.cells, expected.cells);
            }
            _ => panic!("image source variants differ"),
        }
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
    fn round_trips_single_image_in_binary_format() {
        let source = ImageSource::Single(Image {
            size: Size::new(4, 1),
            cells: vec![
                colored_cell(),
                Cell::transparent(),
                Cell::new('Z'),
                Cell::new('Z'),
            ],
        });

        let decoded = from_binary(&to_binary(&source).unwrap()).unwrap();

        assert_sources_equal(decoded, source);
    }

    #[test]
    fn round_trips_atlas_and_compresses_repeated_cells() {
        let source = ImageSource::Atlas(ImageAtlas::new(
            1,
            Size::new(1_000, 1),
            vec![Cell::new('R'); 2_000],
        ));
        let binary = to_binary(&source).unwrap();
        assert!(binary.len() < 64);

        let decoded = from_binary(&binary).unwrap();

        assert_sources_equal(decoded, source);
    }

    #[test]
    fn rejects_invalid_ron() {
        assert!(from_ron("not an image source").is_err());
    }

    #[test]
    fn rejects_invalid_binary_headers_runs_and_trailing_data() {
        assert!(matches!(
            from_binary(b""),
            Err(ImageSourceBinaryError::UnexpectedEnd)
        ));

        let source = ImageSource::Single(Image {
            size: Size::new(1, 1),
            cells: vec![Cell::transparent()],
        });
        let mut binary = to_binary(&source).unwrap();
        binary[8] = BINARY_VERSION + 1;
        assert!(matches!(
            from_binary(&binary),
            Err(ImageSourceBinaryError::UnsupportedVersion(version))
                if version == BINARY_VERSION + 1
        ));

        let mut binary = to_binary(&source).unwrap();
        binary[22..30].copy_from_slice(&0_u64.to_le_bytes());
        assert!(matches!(
            from_binary(&binary),
            Err(ImageSourceBinaryError::InvalidRunLength)
        ));

        let mut binary = to_binary(&source).unwrap();
        binary[34] = 255;
        assert!(matches!(
            from_binary(&binary),
            Err(ImageSourceBinaryError::InvalidColorTag(255))
        ));

        let mut binary = to_binary(&source).unwrap();
        binary.extend_from_slice(&[0]);
        assert!(matches!(
            from_binary(&binary),
            Err(ImageSourceBinaryError::TrailingData)
        ));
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

    #[test]
    fn saves_and_loads_a_binary_file() {
        let path =
            std::env::temp_dir().join(format!("clione-image-source-{}.bclimg", std::process::id()));
        let source = ImageSource::Single(Image {
            size: Size::new(1, 1),
            cells: vec![colored_cell()],
        });

        save_binary(&path, &source).unwrap();
        let loaded = load_binary(&path).unwrap();
        fs::remove_file(path).unwrap();

        assert_sources_equal(loaded, source);
    }
}
