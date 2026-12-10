use clione_core::{Layer, Rect, Vec2};
use std::collections::HashSet;

/// A camera is a component that defines a view into the world.
#[derive(Debug, Clone)]
pub struct Camera {
    /// Offset from the view's top-left corner to the camera transform's
    /// translation, in world coordinates. `(0, 0)` aligns the top-left with
    /// the camera transform.
    pub center: Vec2,
    /// The size of the camera view and left-top corner position of the camera view in the `Frame`.
    pub target_rect: Rect,
    /// Layers rendered by this camera. A sprite is rendered when its layer is
    /// in this set.
    pub layer: HashSet<Layer>,
    /// The order of the camera view. Cameras with higher order will be rendered on top of cameras with lower order.
    pub order: i32,
    /// Whether the camera is active. Only active cameras will be rendered.
    pub is_active: bool,
}

impl Default for Camera {
    fn default() -> Self {
        let mut layers = HashSet::new();
        layers.insert(Layer(0));
        Self {
            center: Vec2::default(),
            target_rect: Rect::default(),
            layer: layers,
            order: 0,
            is_active: true,
        }
    }
}
