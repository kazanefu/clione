use crate::image::ImageSource;
use clione_core::*;

/// A sprite is a collection of cells that can be rendered.
pub struct Sprite {
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// The layer of the sprite. cameras can render specific layers.
    pub layer: Layer,
    /// The center of the sprite. This is the point that will be used as the origin when rendering the sprite.
    /// (0, 0) is the top-left corner of the sprite, and (width, height) is the bottom-right corner of the sprite.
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
    /// same as default
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the cells of the sprite's image, if available.
    pub fn cells(&self) -> Option<&[Cell]> {
        self.image.asset.cells_at(self.atlas_index)
    }

    /// set priority, and return self for method chaining
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// set center, and return self for method chaining
    pub fn with_center(mut self, center: Vec2) -> Self {
        self.center = center;
        self
    }

    /// set image, and return self for method chaining
    pub fn with_image(mut self, image: Handle<ImageSource>) -> Self {
        self.image = image;
        self
    }

    /// create a sprite from an image handle
    pub fn from_image(image: Handle<ImageSource>) -> Self {
        Self {
            image,
            ..Self::default()
        }
    }
}

/// A text sprite is a collection of cells that can be rendered, with text content.
pub struct TextSprite {
    /// The text content of the sprite. This will be converted to cells for rendering.
    pub text: String,
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// The center of the sprite. This is the point that will be used as the origin when rendering the sprite.
    /// (0, 0) is the top-left corner of the sprite, and (width, height) is the bottom-right corner of the sprite.
    pub center: Vec2,
    /// The layer of the sprite. cameras can render specific layers.
    pub layer: Layer,
    /// Whether the sprite is active. Only active sprites will be rendered.
    pub active: bool,
    /// A cache of the cells of the sprite. This is used to avoid recalculating the cells every frame.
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
    /// Returns the center of the sprite. This is the point that will be used as the origin when rendering the sprite.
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
    /// create a text sprite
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

    /// update the cells cache of the text sprite. This will convert the text to cells for rendering.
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
        Size::new(self.text.len() as u16, 1)
    }
}

/// A sprite that is defined by a collection of cells, rather than an image.
pub struct CellsSprite {
    /// The cells of the sprite. This is the collection of cells that will be rendered.
    pub cells: Vec<Cell>,
    /// The size of the sprite. This is the width and height of the sprite in cells.
    pub size: Size,
    /// The priority of the sprite. Sprites with higher priority will be rendered on top of sprites with lower priority.
    pub priority: i32,
    /// The center of the sprite. This is the point that will be used as the origin when rendering the sprite.
    /// (0, 0) is the top-left corner of the sprite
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
