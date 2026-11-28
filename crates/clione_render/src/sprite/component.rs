use crate::image::ImageSource;
use clione_core::*;

/// A sprite is a collection of cells that can be rendered.
pub struct Sprite {
    pub priority: i32,
    pub center: Point,
    pub image: Handle<ImageSource>,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            priority: 0,
            center: Point::default(),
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
    pub fn with_center(mut self, center: Point) -> Self {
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
