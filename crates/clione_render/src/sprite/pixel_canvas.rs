use clione_core::{Cell, Color, Layer, Size, Vec2, Vec2i};

use crate::RenderableSprite;

const UPPER_HALF: char = '▀';
const LOWER_HALF: char = '▄';

/// A component with a picture made of pixels, two in each terminal cell.
///
/// Every cell shows an upper and a lower pixel with a half block character. The pixels
/// are roughly square, because terminal cells are about twice as high as wide.
///
/// The entity also needs a [`Transform`](clione_core::Transform). Its position and
/// [`center`](Self::center) are measured in cells, like those of other sprites.
///
/// [`Color::Transparent`] pixels show what lies below the canvas. A cell can only hold
/// two colors, so where a half transparent cell covers another canvas, the pixel below
/// may show the wrong color. Draw everything that overlaps into one canvas.
///
/// ```
/// use clione_core::{Color, Size, Vec2i};
/// use clione_render::PixelCanvas;
///
/// // Fills 80x24 cells.
/// let mut canvas = PixelCanvas::new(Size::new(80, 48));
/// canvas.set(Vec2i::new(3, 5), Color::rgb(255, 200, 0));
/// assert_eq!(canvas.get(Vec2i::new(3, 5)), Some(Color::rgb(255, 200, 0)));
/// assert_eq!(canvas.get(Vec2i::new(3, 4)), Some(Color::Transparent));
/// ```
#[derive(Debug, Clone)]
pub struct PixelCanvas {
    size: Size,
    /// The displayed cells, which are the only storage of the pixels.
    cells: Vec<Cell>,
    /// The drawing priority. Within a camera, higher priorities draw over lower ones.
    pub priority: i32,
    /// Offset from the canvas's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The layer. Only cameras that include it show the canvas.
    pub layer: Layer,
    /// Whether the canvas is drawn.
    pub active: bool,
}

fn encode(upper: Color, lower: Color) -> Cell {
    let (glyph, foreground, background) = match (upper, lower) {
        (Color::Transparent, Color::Transparent) => return Cell::transparent(),
        (Color::Transparent, lower) => (LOWER_HALF, lower, Color::Transparent),
        (upper, lower) => (UPPER_HALF, upper, lower),
    };
    Cell::new(glyph)
        .foreground(foreground)
        .background(background)
}

/// Returns the upper and the lower pixel.
fn decode(cell: Cell) -> (Color, Color) {
    match cell.glyph {
        None => (Color::Transparent, Color::Transparent),
        Some(LOWER_HALF) => (Color::Transparent, cell.foreground),
        Some(_) => (cell.foreground, cell.background),
    }
}

fn cell_count(size: Size) -> usize {
    usize::from(size.width) * usize::from(size.height.div_ceil(2))
}

impl PixelCanvas {
    /// Creates a transparent canvas with a size in pixels.
    ///
    /// It is as wide as the same number of cells and half as high. Pixels with
    /// [`Color::Default`] use the default text color in the upper half of a cell and
    /// the default background in the lower half, so prefer other colors.
    pub fn new(size: Size) -> Self {
        Self {
            size,
            cells: vec![Cell::transparent(); cell_count(size)],
            priority: 0,
            center: Vec2::default(),
            layer: Layer(0),
            active: true,
        }
    }

    /// Returns the width and height in pixels.
    pub const fn pixel_size(&self) -> Size {
        self.size
    }

    /// Changes the size in pixels and makes the canvas transparent.
    pub fn resize(&mut self, size: Size) {
        self.size = size;
        self.cells.clear();
        self.cells.resize(cell_count(size), Cell::transparent());
    }

    /// Returns the index of the cell with the pixel and whether it is the lower one.
    fn locate(&self, point: Vec2i) -> Option<(usize, bool)> {
        if point.x < 0
            || point.y < 0
            || point.x >= i32::from(self.size.width)
            || point.y >= i32::from(self.size.height)
        {
            return None;
        }
        let row = (point.y / 2) as usize;
        let index = row * usize::from(self.size.width) + point.x as usize;
        Some((index, point.y % 2 == 1))
    }

    /// Returns the color of a pixel, or `None` outside the canvas.
    pub fn get(&self, point: Vec2i) -> Option<Color> {
        self.locate(point).map(|(index, is_lower)| {
            let (upper, lower) = decode(self.cells[index]);
            if is_lower { lower } else { upper }
        })
    }

    /// Sets the color of a pixel, returning whether it is inside the canvas.
    pub fn set(&mut self, point: Vec2i, color: Color) -> bool {
        let Some((index, is_lower)) = self.locate(point) else {
            return false;
        };
        let (upper, lower) = decode(self.cells[index]);
        self.cells[index] = if is_lower {
            encode(upper, color)
        } else {
            encode(color, lower)
        };
        true
    }

    /// Sets every pixel to a color.
    pub fn fill(&mut self, color: Color) {
        self.cells.fill(encode(color, color));
        if self.size.height % 2 == 1 {
            // The last row of cells has no lower pixels.
            let last_row = self.cells.len() - usize::from(self.size.width);
            self.cells[last_row..].fill(encode(color, Color::Transparent));
        }
    }

    /// Makes every pixel transparent.
    pub fn clear(&mut self) {
        self.cells.fill(Cell::transparent());
    }

    /// Fills a rectangle of pixels. Parts outside the canvas are ignored.
    pub fn fill_rect(&mut self, min: Vec2i, size: Size, color: Color) {
        let end_x = min.x.saturating_add(i32::from(size.width));
        let end_y = min.y.saturating_add(i32::from(size.height));
        for y in min.y.max(0)..end_y.min(i32::from(self.size.height)) {
            for x in min.x.max(0)..end_x.min(i32::from(self.size.width)) {
                self.set(Vec2i::new(x, y), color);
            }
        }
    }
}

impl RenderableSprite for PixelCanvas {
    fn cells(&self) -> Option<&[Cell]> {
        Some(&self.cells)
    }

    fn priority(&self) -> i32 {
        self.priority
    }

    fn center(&self) -> Vec2 {
        self.center
    }

    fn layer(&self) -> Layer {
        self.layer
    }

    fn active(&self) -> bool {
        self.active
    }

    /// Returns the size in cells.
    fn size(&self) -> Size {
        Size::new(self.size.width, self.size.height.div_ceil(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color::rgb(255, 0, 0);
    const BLUE: Color = Color::rgb(0, 0, 255);

    #[test]
    fn pixels_are_independent() {
        let colors = [RED, BLUE, Color::Transparent];
        for first in colors {
            for second in colors {
                let mut canvas = PixelCanvas::new(Size::new(1, 2));
                canvas.set(Vec2i::new(0, 1), first);
                canvas.set(Vec2i::new(0, 0), second);
                canvas.set(Vec2i::new(0, 1), second);
                canvas.set(Vec2i::new(0, 1), first);
                assert_eq!(canvas.get(Vec2i::new(0, 0)), Some(second));
                assert_eq!(canvas.get(Vec2i::new(0, 1)), Some(first));
            }
        }
    }

    #[test]
    fn odd_height_leaves_the_last_half_transparent() {
        let mut canvas = PixelCanvas::new(Size::new(2, 3));
        canvas.fill(RED);
        assert_eq!(RenderableSprite::size(&canvas), Size::new(2, 2));
        assert_eq!(canvas.cells[3].background, Color::Transparent);
        assert_eq!(canvas.get(Vec2i::new(1, 2)), Some(RED));
        assert!(!canvas.set(Vec2i::new(1, 3), BLUE));
        PixelCanvas::new(Size::new(0, 3)).fill(RED);
    }

    #[test]
    fn fill_rect_is_clipped() {
        let mut canvas = PixelCanvas::new(Size::new(4, 4));
        canvas.fill_rect(Vec2i::new(-1, 3), Size::new(3, 9), BLUE);
        let filled = (0..16)
            .filter(|i| canvas.get(Vec2i::new(i % 4, i / 4)) == Some(BLUE))
            .count();
        assert_eq!(filled, 2);
    }
}
