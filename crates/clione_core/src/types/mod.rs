use crate::math::Vec2i;

/// A non-negative terminal/grid size.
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

/// An axis-aligned rectangle in terminal coordinates.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rect {
    /// Top-left position.
    pub min: Vec2i,
    /// Extent of the rectangle.
    pub size: Size,
}

impl Rect {
    /// Creates a rectangle.
    pub const fn new(min: Vec2i, size: Size) -> Self {
        Self { min, size }
    }

    /// Returns whether a point lies inside the rectangle.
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
    /// Preserve the color from a lower layer.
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
    /// Converts an indexed color to RGB, leaving other colors unchanged.
    pub const fn convert_to_rgb(self) -> Self {
        match self {
            Self::Indexed(index) => {
                let r = (index >> 5) * 255 / 7;
                let g = ((index >> 2) & 0b111) * 255 / 7;
                let b = (index & 0b11) * 255 / 3;
                Self::Rgb { r, g, b }
            }
            Self::Rgb { .. } => self,
            _ => Self::Default,
        }
    }
}

/// A single terminal cell with optional glyph and colors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell {
    /// Character displayed by the cell. `None` preserves the lower layer's glyph
    /// when cells are composited into an [`OutputFrame`].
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
    /// Creates a cell.
    pub const fn new(character: char) -> Self {
        Self {
            glyph: Some(character),
            foreground: Color::Default,
            background: Color::Default,
        }
    }

    /// Creates a fully transparent cell.
    pub const fn transparent() -> Self {
        Self {
            glyph: None,
            foreground: Color::Transparent,
            background: Color::Transparent,
        }
    }

    /// Sets the foreground color.
    pub const fn foreground(mut self, color: Color) -> Self {
        self.foreground = color;
        self
    }

    /// Sets the background color.
    pub const fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Returns whether the glyph is transparent.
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

/// A render layer identifier used by cameras to select sprites.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Layer(pub i16);

/// A terminal frame made of cells.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    size: Size,
    cells: Vec<Cell>,
}

impl Frame {
    /// Creates a cleared frame.
    pub fn new(size: Size) -> Self {
        Self {
            size,
            cells: vec![Cell::default(); usize::from(size.width) * usize::from(size.height)],
        }
    }

    /// Create a frame with all cells transparent.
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

    /// Clears every cell.
    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());
    }

    /// Clears every cell to transparent.
    pub fn clear_transparent(&mut self) {
        self.cells.fill(Cell::transparent());
    }

    /// Sets a cell, returning whether the position was inside the frame.
    pub fn set(&mut self, point: Vec2i, cell: Cell) -> bool {
        let Some(index) = self.index(point) else {
            return false;
        };
        self.cells[index] = cell;
        true
    }

    /// Returns a cell at a position.
    pub fn get(&self, point: Vec2i) -> Option<Cell> {
        self.index(point).map(|index| self.cells[index])
    }
    /// Returns the index of a cell at a position, or `None` if the position is outside the frame.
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

    /// Returns a slice of all cells in the frame.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Updates the frame with the contents of another frame, resizing if necessary.
    pub fn project_from_frame(&mut self, source_frame: &Frame) {
        self.cells.clear();
        self.cells.extend_from_slice(source_frame.cells());
        self.size = source_frame.size();
    }

    /// Returns an iterator over all cells in the frame, yielding their position and value.
    pub fn iter(&self) -> impl Iterator<Item = (Vec2i, Cell)> + '_ {
        self.cells.iter().enumerate().map(move |(index, &cell)| {
            let x = index % usize::from(self.size.width);
            let y = index / usize::from(self.size.width);
            (Vec2i::new(x as i32, y as i32), cell)
        })
    }
}

/// A frame with the order of rendered layers.
pub struct OutputFrame {
    /// The frame to be rendered.
    pub frame: Frame,

    /// The order of rendered glyphs. Each tuple contains camera_order and object_priority.
    pub glyph_order: Vec<(i32, i32)>,

    /// The order of rendered backgrounds. Each tuple contains camera_order and object_priority.
    pub background_order: Vec<(i32, i32)>,

    /// The order of rendered foregrounds. Each tuple contains camera_order and object_priority.
    pub foreground_order: Vec<(i32, i32)>,
}

impl OutputFrame {
    /// Creates a new output frame with the given size.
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

    /// Refreshes the rendered order, clearing it for the next frame.
    pub fn refresh_rendered_order(&mut self) {
        self.glyph_order.fill((i32::MIN, i32::MIN));
        self.background_order.fill((i32::MIN, i32::MIN));
        self.foreground_order.fill((i32::MIN, i32::MIN));
    }

    /// Clears the frame and refreshes the rendered order.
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

    /// Attempts to set a cell at a position using camera order and object
    /// priority. Returns whether the position is inside the frame.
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
pub use input::{
    ButtonState, InputEvent, InputState, Key, KeyCode, KeyboardEvent, KeyboardModifiers,
};

/// A newtype wrapper for a terminal size value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TerminalSize(pub Size);
