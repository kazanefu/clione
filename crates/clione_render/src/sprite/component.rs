use crate::image::ImageSource;
use clione_core::*;

/// A component that draws a shared image.
///
/// The entity also needs a [`Transform`].
///
/// ```
/// use clione_core::{Assets, Transform, Vec2, World};
/// use clione_render::{Image, ImageSource, Sprite};
///
/// let mut assets = Assets::new();
/// assets.insert("ship", ImageSource::Single(Image::from_raw_text("/^\\")));
///
/// let mut world = World::new();
/// let ship = world.spawn();
/// world.insert(ship, Sprite::from_image(assets.get(&"ship").unwrap()));
/// world.insert(ship, Transform::from_translation(Vec2::new(10.0, 5.0)));
/// ```
#[derive(Debug, Clone)]
pub struct Sprite {
    /// The drawing priority. Within a camera, higher priorities draw over lower ones.
    pub priority: i32,
    /// The layer. Only cameras that include it show the sprite.
    pub layer: Layer,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The image to draw.
    pub image: Handle<ImageSource>,
    /// The image to show if the source is an atlas. Must be 0 for a single image.
    pub atlas_index: usize,
    /// Whether the sprite is drawn.
    pub active: bool,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            priority: 0,
            center: Vec2::default(),
            layer: Layer(0),
            image: Handle::<ImageSource>::default(),
            atlas_index: 0,
            active: true,
        }
    }
}

impl Sprite {
    /// Creates a sprite with an empty image and default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the cells of the selected image, or `None` if the index is out of
    /// range.
    pub fn cells(&self) -> Option<&[Cell]> {
        self.image.asset.cells_at(self.atlas_index)
    }

    /// Sets the drawing priority.
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the offset from the top-left corner to the transform position.
    pub fn with_center(mut self, center: Vec2) -> Self {
        self.center = center;
        self
    }

    /// Sets the image.
    pub fn with_image(mut self, image: Handle<ImageSource>) -> Self {
        self.image = image;
        self
    }

    /// Creates a sprite from an image handle.
    pub fn from_image(image: Handle<ImageSource>) -> Self {
        Self {
            image,
            ..Self::default()
        }
    }
}

/// A component that draws a single line of text.
///
/// Characters that are two columns wide, such as Japanese, occupy two cells.
///
/// The entity also needs a [`Transform`]. Nothing is drawn until
/// [`update_cells_cache`](Self::update_cells_cache) is called, and it must be called
/// again after every change to the text or colors:
///
/// ```
/// use clione_core::Color;
/// use clione_render::TextSprite;
///
/// let mut label = TextSprite::new("SCORE 0");
/// label.foreground_color = Color::Indexed(2);
/// label.update_cells_cache();
/// ```
#[derive(Debug, Clone)]
pub struct TextSprite {
    /// The text.
    pub text: String,
    /// The drawing priority. Within a camera, higher priorities draw over lower ones.
    pub priority: i32,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The layer. Only cameras that include it show the sprite.
    pub layer: Layer,
    /// Whether the sprite is drawn.
    pub active: bool,
    /// The cells to draw, created by [`TextSprite::update_cells_cache`].
    pub cells_cache: Option<Vec<Cell>>,
    /// The text color.
    pub foreground_color: Color,
    /// The color behind the text.
    pub background_color: Color,
}

/// A component that [`render_sprite`](crate::render_sprite) can draw.
///
/// Implement it to add your own sprite types.
pub trait RenderableSprite: Sync + Send + 'static {
    /// Returns the cells row by row, or `None` to draw nothing.
    fn cells(&self) -> Option<&[Cell]>;
    /// Returns the drawing priority. Higher priorities draw over lower ones.
    fn priority(&self) -> i32;
    /// Returns the offset from the sprite's top-left corner to the entity
    /// transform's translation.
    fn center(&self) -> Vec2;
    /// Returns the layer that cameras use to select the sprite.
    fn layer(&self) -> Layer;
    /// Returns whether the sprite is drawn.
    fn active(&self) -> bool;
    /// Returns the width and height in cells.
    fn size(&self) -> Size;
}

impl RenderableSprite for Sprite {
    fn cells(&self) -> Option<&[Cell]> {
        self.cells()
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
    fn size(&self) -> Size {
        self.image.asset.size()
    }
}

/// Appends the cells of a line of text, two for each wide character.
pub(crate) fn push_text_cells(
    cells: &mut Vec<Cell>,
    text: &str,
    foreground: Color,
    background: Color,
) {
    let cell = |glyph| {
        Cell::new(glyph)
            .foreground(foreground)
            .background(background)
    };
    for character in text.chars() {
        cells.push(cell(character));
        if char_width(character) == 2 {
            cells.push(cell(Cell::WIDE_TAIL));
        }
    }
}

impl TextSprite {
    /// Creates a text sprite with default colors and an empty cell cache.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            priority: 0,
            center: Vec2::default(),
            layer: Layer(0),
            active: true,
            cells_cache: None,
            foreground_color: Color::Default,
            background_color: Color::Default,
        }
    }

    /// Rebuilds the drawn cells from the current text and colors.
    pub fn update_cells_cache(&mut self) {
        let cells = self.cells_cache.get_or_insert_default();
        cells.clear();
        push_text_cells(
            cells,
            &self.text,
            self.foreground_color,
            self.background_color,
        );
    }
}

impl RenderableSprite for TextSprite {
    fn cells(&self) -> Option<&[Cell]> {
        if let Some(cells) = &self.cells_cache {
            return Some(cells);
        }
        None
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

    fn size(&self) -> Size {
        Size::new(text_width(&self.text) as u16, 1)
    }
}

/// A component that draws its own cells.
///
/// Use it for pictures that change or are unique. The entity also needs a
/// [`Transform`].
#[derive(Debug, Clone)]
pub struct CellsSprite {
    /// The cells, row by row.
    pub cells: Vec<Cell>,
    /// The width and height in cells.
    pub size: Size,
    /// The drawing priority. Within a camera, higher priorities draw over lower ones.
    pub priority: i32,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The layer. Only cameras that include it show the sprite.
    pub layer: Layer,
    /// Whether the sprite is drawn.
    pub active: bool,
}

impl RenderableSprite for CellsSprite {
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

    fn size(&self) -> Size {
        self.size
    }
}
