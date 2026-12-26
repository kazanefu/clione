use crate::math::Vec2i;

/// A size in terminal cells.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Size {
    /// Width in cells.
    pub width: u16,
    /// Height in cells.
    pub height: u16,
}

impl Size {
    /// Creates a size.
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
}

/// An axis-aligned rectangle in terminal cells.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rect {
    /// Top-left position.
    pub min: Vec2i,
    /// Width and height.
    pub size: Size,
}

impl Rect {
    /// Creates a rectangle.
    pub const fn new(min: Vec2i, size: Size) -> Self {
        Self { min, size }
    }

    /// Returns whether a point lies inside the rectangle.
    ///
    /// The right and bottom edges are exclusive.
    pub fn contains(self, point: Vec2i) -> bool {
        point.x >= self.min.x
            && point.y >= self.min.y
            && point.x < self.min.x + i32::from(self.size.width)
            && point.y < self.min.y + i32::from(self.size.height)
    }
}

/// A terminal color independent of any concrete output protocol.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    /// Use the terminal's default color.
    Default,
    /// A 256-color palette entry.
    Indexed(u8),
    /// An RGB color.
    Rgb {
        /// Red channel.
        r: u8,
        /// Green channel.
        g: u8,
        /// Blue channel.
        b: u8,
    },
    /// No color of its own; the color of a lower layer shows through.
    Transparent,
}

impl Color {
    /// Creates an RGB color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::Rgb { r, g, b }
    }
    /// Converts a transparent color to the default color, leaving other colors unchanged.
    pub const fn convert_transparent_to_default(self) -> Self {
        match self {
            Self::Transparent => Self::Default,
            _ => self,
        }
    }
    /// Converts any color to an RGB value.
    ///
    /// Indexed colors are approximated by reading the index as 3 bits of red, 3
    /// bits of green, and 2 bits of blue, which differs from the usual terminal
    /// palette. Default and transparent colors become [`Color::Default`].
    pub const fn convert_to_rgb(self) -> Self {
        match self {
            Self::Indexed(index) => {
                let index = index as u16;
                let r = ((index >> 5) * 255 / 7) as u8;
                let g = (((index >> 2) & 0b111) * 255 / 7) as u8;
                let b = ((index & 0b11) * 255 / 3) as u8;
                Self::Rgb { r, g, b }
            }
            Self::Rgb { .. } => self,
            _ => Self::Default,
        }
    }
}

/// A terminal cell with an optional glyph and colors.
///
/// ```
/// use clione_core::{Cell, Color};
///
/// let cell = Cell::new('@').foreground(Color::rgb(255, 200, 0));
/// assert_eq!(cell.glyph, Some('@'));
/// assert_eq!(cell.background, Color::Default);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell {
    /// The displayed character.
    ///
    /// A character that is two columns wide also covers the next cell, which must
    /// contain [`Cell::WIDE_TAIL`] or no glyph. See [`char_width`].
    ///
    /// `None` keeps the glyph of a lower layer when cells are composited into an
    /// [`OutputFrame`].
    pub glyph: Option<char>,
    /// Foreground color.
    pub foreground: Color,
    /// Background color.
    pub background: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            glyph: None,
            foreground: Color::Default,
            background: Color::Default,
        }
    }
}

impl Cell {
    /// The glyph of the cell covered by the right half of a wide character.
    ///
    /// It hides the glyphs of lower layers there. Without the wide character to its
    /// left it is displayed as a space.
    pub const WIDE_TAIL: char = '\0';

    /// Creates a cell with a character and default colors.
    pub const fn new(character: char) -> Self {
        Self {
            glyph: Some(character),
            foreground: Color::Default,
            background: Color::Default,
        }
    }

    /// Creates a cell that leaves lower layers unchanged.
    pub const fn transparent() -> Self {
        Self {
            glyph: None,
            foreground: Color::Transparent,
            background: Color::Transparent,
        }
    }

    /// Returns the cell with another foreground color.
    pub const fn foreground(mut self, color: Color) -> Self {
        self.foreground = color;
        self
    }

    /// Returns the cell with another background color.
    pub const fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Returns whether the cell has no glyph.
    pub const fn is_glyph_transparent(self) -> bool {
        self.glyph.is_none()
    }

    /// Returns whether both glyph and colors are transparent.
    pub const fn is_transparent(self) -> bool {
        self.glyph.is_none()
            && matches!(self.foreground, Color::Transparent)
            && matches!(self.background, Color::Transparent)
    }
}

/// A label that cameras use to select sprites.
///
/// Layers do not define the drawing order. That is decided by the camera order and
/// the sprite priority.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Layer(pub i16);

/// A grid of cells stored row by row, with `(0, 0)` at the top left.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    size: Size,
    cells: Vec<Cell>,
}

impl Frame {
    /// Creates a frame filled with [`Cell::default`].
    pub fn new(size: Size) -> Self {
        Self {
            size,
            cells: vec![Cell::default(); usize::from(size.width) * usize::from(size.height)],
        }
    }

    /// Creates a frame filled with [`Cell::transparent`].
    pub fn new_transparent(size: Size) -> Self {
        Self {
            size,
            cells: vec![Cell::transparent(); usize::from(size.width) * usize::from(size.height)],
        }
    }

    /// Returns the frame size.
    pub const fn size(&self) -> Size {
        self.size
    }

    /// Resets every cell to [`Cell::default`].
    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());
    }

    /// Resets every cell to [`Cell::transparent`].
    pub fn clear_transparent(&mut self) {
        self.cells.fill(Cell::transparent());
    }

    /// Replaces a cell, returning whether the position is inside the frame.
    pub fn set(&mut self, point: Vec2i, cell: Cell) -> bool {
        let Some(index) = self.index(point) else {
            return false;
        };
        self.cells[index] = cell;
        true
    }

    /// Returns the cell at a position, or `None` outside the frame.
    pub fn get(&self, point: Vec2i) -> Option<Cell> {
        self.index(point).map(|index| self.cells[index])
    }
    /// Returns the index into [`Frame::cells`] of a position, or `None` outside
    /// the frame.
    pub fn index(&self, point: Vec2i) -> Option<usize> {
        if point.x < 0
            || point.y < 0
            || point.x >= i32::from(self.size.width)
            || point.y >= i32::from(self.size.height)
        {
            return None;
        }
        Some(point.y as usize * usize::from(self.size.width) + point.x as usize)
    }

    /// Returns all cells, row by row.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Replaces the contents and size with those of another frame.
    ///
    /// Reuses the existing allocation when possible.
    pub fn project_from_frame(&mut self, source_frame: &Frame) {
        self.cells.clear();
        self.cells.extend_from_slice(source_frame.cells());
        self.size = source_frame.size();
    }

    /// Iterates over all positions and cells, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Vec2i, Cell)> + '_ {
        self.cells.iter().enumerate().map(move |(index, &cell)| {
            let x = index % usize::from(self.size.width);
            let y = index / usize::from(self.size.width);
            (Vec2i::new(x as i32, y as i32), cell)
        })
    }
}

/// The frame that all cameras draw into.
///
/// For the glyph, the foreground, and the background of every cell it remembers
/// which camera order and sprite priority wrote them. Each of the three is only
/// overwritten by an equal or higher rank, so drawing order does not matter unless
/// ranks are equal.
pub struct OutputFrame {
    /// The composited cells.
    pub frame: Frame,

    /// The `(camera order, sprite priority)` that wrote each glyph.
    pub glyph_order: Vec<(i32, i32)>,

    /// The `(camera order, sprite priority)` that wrote each background.
    pub background_order: Vec<(i32, i32)>,

    /// The `(camera order, sprite priority)` that wrote each foreground.
    pub foreground_order: Vec<(i32, i32)>,
}

impl OutputFrame {
    /// Creates a transparent output frame.
    pub fn new(size: Size) -> Self {
        Self {
            frame: Frame::new_transparent(size),
            glyph_order: vec![(i32::MIN, i32::MIN); size.width as usize * size.height as usize],
            background_order: vec![
                (i32::MIN, i32::MIN);
                size.width as usize * size.height as usize
            ],
            foreground_order: vec![
                (i32::MIN, i32::MIN);
                size.width as usize * size.height as usize
            ],
        }
    }

    /// Changes the size and makes the frame transparent.
    pub fn resize(&mut self, size: Size) {
        let len = usize::from(size.width) * usize::from(size.height);
        self.frame.size = size;
        self.frame.cells.resize(len, Cell::transparent());
        self.glyph_order.resize(len, (i32::MIN, i32::MIN));
        self.background_order.resize(len, (i32::MIN, i32::MIN));
        self.foreground_order.resize(len, (i32::MIN, i32::MIN));
        self.clear();
    }

    /// Forgets all recorded ranks without changing the cells.
    pub fn refresh_rendered_order(&mut self) {
        self.glyph_order.fill((i32::MIN, i32::MIN));
        self.background_order.fill((i32::MIN, i32::MIN));
        self.foreground_order.fill((i32::MIN, i32::MIN));
    }

    /// Makes the frame transparent and forgets all recorded ranks.
    pub fn clear(&mut self) {
        self.frame.clear_transparent();
        self.refresh_rendered_order();
    }

    fn set_glyph(
        &mut self,
        index: usize,
        glyph: Option<char>,
        camera_order: i32,
        object_priority: i32,
    ) {
        let (existing_camera_order, existing_sprite_priority) = self.glyph_order[index];
        if camera_order > existing_camera_order
            || (camera_order == existing_camera_order
                && object_priority >= existing_sprite_priority)
        {
            self.frame.cells[index].glyph = glyph;
            self.glyph_order[index] = (camera_order, object_priority);
        }
    }
    fn set_background(
        &mut self,
        index: usize,
        background: Color,
        camera_order: i32,
        object_priority: i32,
    ) {
        let (existing_camera_order, existing_sprite_priority) = self.background_order[index];
        if camera_order > existing_camera_order
            || (camera_order == existing_camera_order
                && object_priority >= existing_sprite_priority)
        {
            self.frame.cells[index].background = background;
            self.background_order[index] = (camera_order, object_priority);
        }
    }
    fn set_foreground(
        &mut self,
        index: usize,
        foreground: Color,
        camera_order: i32,
        object_priority: i32,
    ) {
        let (existing_camera_order, existing_sprite_priority) = self.foreground_order[index];
        if camera_order > existing_camera_order
            || (camera_order == existing_camera_order
                && object_priority >= existing_sprite_priority)
        {
            self.frame.cells[index].foreground = foreground;
            self.foreground_order[index] = (camera_order, object_priority);
        }
    }

    /// Draws a cell with the given rank, returning whether the position is
    /// inside the frame.
    ///
    /// Transparent parts of the cell and parts that were already drawn with a
    /// higher rank are left unchanged.
    pub fn set(
        &mut self,
        point: Vec2i,
        cell: Cell,
        camera_order: i32,
        object_priority: i32,
    ) -> bool {
        let Some(index) = self.frame.index(point) else {
            return false;
        };
        if cell.glyph.is_some() {
            self.set_glyph(index, cell.glyph, camera_order, object_priority);
        }
        if cell.background != Color::Transparent {
            self.set_background(index, cell.background, camera_order, object_priority);
        }
        if cell.foreground != Color::Transparent {
            self.set_foreground(index, cell.foreground, camera_order, object_priority);
        }
        true
    }
}

mod input;
mod width;
pub use input::{
    ButtonState, InputEvent, InputState, Key, KeyCode, KeyboardEvent, KeyboardModifiers,
    MouseButton, MouseEvent, MouseEventKind,
};
pub use width::{char_width, text_width};

/// The size of a terminal.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TerminalSize(pub Size);
