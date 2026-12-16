use crate::image::ImageSource;
use clione_core::*;

/// A sprite is a collection of cells that can be rendered.
#[derive(Debug, Clone)]
pub struct Sprite {
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// The layer of the sprite. Cameras can render specific layers.
    pub layer: Layer,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The image of the sprite. This is the collection of cells that will be rendered.
    pub image: Handle<ImageSource>,
    /// The index of the sprite in the atlas. This is used for rendering sprites from an atlas.
    pub atlas_index: usize,
    /// Whether the sprite is active. Only active sprites will be rendered.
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
    /// Creates a sprite with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the cells of the sprite's image, if available.
    pub fn cells(&self) -> Option<&[Cell]> {
        self.image.asset.cells_at(self.atlas_index)
    }

    /// Sets the priority and returns `self` for method chaining.
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the sprite origin and returns `self` for method chaining.
    pub fn with_center(mut self, center: Vec2) -> Self {
        self.center = center;
        self
    }

    /// Sets the image and returns `self` for method chaining.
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

/// A single-line text sprite rendered as one cell per character.
#[derive(Debug, Clone)]
pub struct TextSprite {
    /// Single-line text converted to one cell per character for rendering.
    pub text: String,
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The layer of the sprite. Cameras can render specific layers.
    pub layer: Layer,
    /// Whether the sprite is active. Only active sprites will be rendered.
    pub active: bool,
    /// Cached cells used for rendering. Call [`TextSprite::update_cells_cache`]
    /// after changing the text or colors; without a cache, the sprite has no cells.
    pub cells_cache: Option<Vec<Cell>>,
    /// The foreground color of the sprite. This will be used for rendering the text.
    pub foreground_color: Color,
    /// The background color of the sprite. This will be used for rendering the text.
    pub background_color: Color,
}

/// A trait for renderable sprites.
pub trait RenderableSprite: Sync + Send + 'static {
    /// Returns the cells of the sprite, if available.
    fn cells(&self) -> Option<&[Cell]>;
    /// Returns the priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    fn priority(&self) -> i32;
    /// Returns the offset from the sprite's top-left corner to the entity
    /// transform's translation.
    fn center(&self) -> Vec2;
    /// Returns the layer of the sprite. cameras can render specific layers.
    fn layer(&self) -> Layer;
    /// Returns whether the sprite is active. Only active sprites will be rendered.
    fn active(&self) -> bool;
    /// Returns the size of the sprite.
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

impl TextSprite {
    /// Creates a text sprite.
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

    /// Updates the cell cache from the current text and colors for rendering.
    pub fn update_cells_cache(&mut self) {
        let cells: Vec<Cell> = self
            .text
            .chars()
            .map(|c| {
                Cell::new(c)
                    .foreground(self.foreground_color)
                    .background(self.background_color)
            })
            .collect();
        self.cells_cache = Some(cells);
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
        Size::new(self.text.chars().count() as u16, 1)
    }
}

/// A sprite that is defined by a collection of cells, rather than an image.
#[derive(Debug, Clone)]
pub struct CellsSprite {
    /// The cells of the sprite. This is the collection of cells that will be rendered.
    pub cells: Vec<Cell>,
    /// The size of the sprite. This is the width and height of the sprite in cells.
    pub size: Size,
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// Offset from the sprite's top-left corner to the entity transform's
    /// translation, in cells. `(0, 0)` aligns the top-left with the transform.
    pub center: Vec2,
    /// The layer of the sprite. cameras can render specific layers.
    pub layer: Layer,
    /// Whether the sprite is active. Only active sprites will be rendered.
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
