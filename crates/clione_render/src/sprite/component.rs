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
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            priority: 0,
            center: Vec2::default(),
            layer: Layer(0),
            image: Handle::<ImageSource>::default(),
        }
    }
}

impl Sprite {
    /// same as default
    pub fn new() -> Self {
        Self::default()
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
